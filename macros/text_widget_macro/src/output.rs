use proc_macro2::{Span, TokenStream};
use quote::{ToTokens, quote};

use crate::ir::{self, Ir, WidgetConfig};

pub fn mk_output(mut ir: Ir) -> TokenStream {
    ir.config.as_mut().map(WidgetConfig::make_pub);
    let mut module_content = TokenStream::new();
    StateBuilder {
        config: ir.config.as_ref(),
        hook_definitions: HookDefinitions(&ir.update_fn),
    }
    .to_tokens(&mut module_content);
    Initializer {
        hooks: HookInitializer(&ir.update_fn),
        config_is_some: ir.config.is_some(),
    }
    .to_tokens(&mut module_content);
    WidgetImpl(&ir).to_tokens(&mut module_content);
    let module_name = camel_to_snake_case(&ir.name.to_string());
    let module_name = syn::Ident::new(&module_name, Span::call_site());
    quote! { pub mod #module_name {
        #module_content
    }}
}

fn camel_to_snake_case(name: &str) -> String {
    let mut res = String::with_capacity(name.len() + 5);
    let mut chars = name.chars();
    let mut prev_was_upper = false;
    res.extend(chars.next().unwrap_or(' ').to_lowercase());
    for char in chars {
        if char.is_uppercase() {
            if prev_was_upper {
                res.extend(char.to_lowercase());
            } else {
                res.push('_');
                res.extend(char.to_lowercase());
            }
            prev_was_upper = true
        } else {
            res.push(char);
        }
    }
    res
}

struct StateBuilder<'a> {
    config: Option<&'a ir::WidgetConfig>,
    hook_definitions: HookDefinitions<'a>,
}

///a match with the same expression in every arm
macro_rules! trivial_match {
    ($expr:expr, $content:expr, $arm:pat) => {
        match $expr {
            $arm => {$content}
        }
    };
    ($expr:expr, $content:expr, $($arm:pat),+) => {
        match $expr {
            $(
                $arm => {
                    $content
                },
            )+
        }
    };
}

impl ir::WidgetConfig {
    fn make_pub(&mut self) {
        use ir::WidgetConfig::{Enum as E, Struct as S, Type as T};
        let pub_vis = syn::Visibility::Public(syn::token::Pub::default());
        trivial_match!(self, item.vis = pub_vis, S(item), E(item), T(item))
    }
}

impl ToTokens for ir::WidgetConfig {
    fn to_tokens(&self, tokens: &mut TokenStream) {
        use ir::WidgetConfig::{Enum as E, Struct as S, Type as T};
        trivial_match!(self, item.to_tokens(tokens), S(item), E(item), T(item))
    }
}

struct HookDefinitions<'a>(&'a ir::UpdateFn);

impl<'a> ToTokens for HookDefinitions<'a> {
    fn to_tokens(&self, tokens: &mut TokenStream) {
        let mut members = TokenStream::new();
        for hook in self.0.hooks() {
            let name = &hook.name;
            let type_anno = &hook.type_annotation;
            members.extend(quote! { #name : #type_anno, });
        }
        tokens.extend(quote! {struct __HookedVars { #members }});
    }
}

impl<'a> ToTokens for StateBuilder<'a> {
    fn to_tokens(&self, tokens: &mut TokenStream) {
        self.config.to_tokens(tokens);
        let config_member = self.config.map(|_| Some(quote! {config : Config}));
        self.hook_definitions.to_tokens(tokens);
        tokens.extend(quote! {struct __State {
            #config_member
            vars: __HookedVars,
        }});
    }
}

struct Initializer<'a> {
    hooks: HookInitializer<'a>,
    config_is_some: bool,
}

impl<'a> ToTokens for Initializer<'a> {
    fn to_tokens(&self, tokens: &mut TokenStream) {
        let hooks = &self.hooks;
        tokens.extend(if self.config_is_some {
            quote! {
            pub fn new(config: Config) -> Box<dyn palkki::__private::Widget> {
                Box::new(__State {
                    vars: #hooks,
                    config,
                })
            }}
        } else {
            quote! {pub fn new() -> Box<dyn palkki::__private::Widget> {
                Box::new(__State {
                    vars: #hooks
                })
            }}
        });
    }
}

struct HookInitializer<'a>(&'a ir::UpdateFn);

impl<'a> ToTokens for HookInitializer<'a> {
    fn to_tokens(&self, tokens: &mut TokenStream) {
        let mut members = TokenStream::new();
        for hook in self.0.hooks() {
            let name = &hook.name;
            let val = &hook.inital_val;
            members.extend(quote! { #name : #val });
        }
        quote! { __HookedVars { #members } }.to_tokens(tokens);
    }
}

struct WidgetImpl<'a>(&'a ir::Ir);

impl<'a> ToTokens for WidgetImpl<'a> {
    fn to_tokens(&self, tokens: &mut TokenStream) {
        let mut impl_content = TokenStream::new();
        let name = &self.0.name.to_string();
        let update_time = &self.0.update_time.0;
        let positioning = &self.0.positioning.0;
        let update_fn_content = UpdateFnImplContent {
            update_fn: &self.0.update_fn,
            config_is_some: self.0.config.is_some(),
        };
        impl_content.extend(quote! {
            fn name(&self) -> &'static str {
                #name
            }
            fn update_time(&self) -> ::std::time::Duration {
                ::std::time::Duration::from_millis( #update_time )
            }
            fn positioning(&self, _: palkki::__private::Vec2) -> palkki::__private::Positioning {
                palkki::__private::#positioning
            }
            fn redraw(&mut self, __block: &mut palkki::__private::DrawableBlock) -> anyhow::Result<()> {
                #update_fn_content
            }
        });
        tokens.extend(quote! { impl palkki::__private::Widget for __State { #impl_content }});
    }
}

struct UpdateFnImplContent<'a> {
    update_fn: &'a ir::UpdateFn,
    config_is_some: bool,
}

impl<'a> ToTokens for UpdateFnImplContent<'a> {
    fn to_tokens(&self, tokens: &mut TokenStream) {
        macro_rules! text_widget_functions {
            ($($name:ident), +) => {
                quote! {
                    $(
                        let mut $name = palkki::__private::RenderFunctions::$name(&__block);
                    )+
                }
            };
        }
        tokens.extend(quote! { let __changed = ::std::cell::Cell::new(false);  });
        if self.config_is_some {
            tokens.extend(quote! {let config = &self.config;});
        }
        for line in &self.update_fn.main {
            match line {
                ir::UpdateFnStmt::Normal(stmt) => stmt.to_tokens(tokens),
                ir::UpdateFnStmt::HookedBinding(hook) => {
                    let name = &hook.name;
                    quote! { let mut #name = palkki::__private::HookedVar::new(&mut self.vars.#name, &__changed); }.to_tokens(tokens);
                }
                ir::UpdateFnStmt::RenderAttr(_) => panic!(),
            }
        }
        if !self.update_fn.render.is_empty() {
            tokens.extend(quote! {
             if !__changed.get() { return Ok(()) };
             __block.damage = palkki::__private::Rect::from_0_0(__block.block.size);
            let __block = ::std::cell::RefCell::new(__block);
            });
            tokens.extend(text_widget_functions!(draw_text, set_bg_color));
        }
        for line in &self.update_fn.render {
            match line {
                ir::UpdateFnStmt::Normal(stmt) => {
                    stmt.to_tokens(tokens);
                }
                _ => panic!(),
            }
        }
        tokens.extend(quote! {return Ok(());});
    }
}
