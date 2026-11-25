#![expect(dead_code)]
use std::collections::HashSet;

use quote::ToTokens;
use syn::{
    Token,
    ext::IdentExt,
    parse::{Parse, ParseStream, discouraged::Speculative},
    spanned::Spanned,
};

///expresses that parsing can fail either from a syntax error, which needs to cause a compile error
///or from the tokens being something else
enum Error {
    NotFound,
    CompileError(syn::Error),
}

fn res_to_option<T>(res: Result<T, Error>) -> Result<Option<T>, syn::Error> {
    match res {
        Ok(v) => Ok(Some(v)),
        Err(Error::NotFound) => Ok(None),
        Err(Error::CompileError(e)) => Err(e),
    }
}

trait ParseErrConvert<T>: Sized {
    fn not_found(self) -> ParseResult<T>;
    fn compile_error(self) -> ParseResult<T>;
}

impl<T> ParseErrConvert<T> for syn::Result<T> {
    fn compile_error(self) -> ParseResult<T> {
        self.map_err(Error::CompileError)
    }
    fn not_found(self) -> ParseResult<T> {
        self.map_err(|_| Error::NotFound)
    }
}

type ParseResult<T> = Result<T, Error>;

trait TryParse: Sized {
    fn try_parse(input: ParseStream) -> ParseResult<Self>;
}

#[derive(Debug)]
pub struct Ir {
    pub name: syn::Ident,
    pub config: Option<WidgetConfig>,
    pub update_time: UpdateTime,
    pub positioning: Positioning,
    pub update_fn: UpdateFn,
}

impl Parse for Ir {
    fn parse(input: syn::parse::ParseStream) -> syn::Result<Self> {
        let name = input.parse::<syn::Ident>().map_err(|mut e| {
            e.combine(input.error("tuuba"));
            e
        })?;
        let input = match syn::__private::parse_braces(input) {
            Ok(braces) => braces.content,
            Err(mut error) => {
                return Err({
                    error.combine(input.error("tuuba"));
                    error
                });
            }
        };
        let mut config = None;
        let mut update_time = None;
        let mut positioning = None;
        let mut update_fn = None;
        let cursor = input.fork();
        while !cursor.is_empty() {
            match {
                if config.is_none()
                    && let Some(res) =
                        res_to_option(WidgetConfig::try_parse(&cursor)).map_err(|mut e| {
                            e.combine(cursor.error("from config"));
                            e
                        })?
                {
                    Some(WidgetProperty::Config(res))
                } else if update_time.is_none()
                    && let Some(res) =
                        res_to_option(UpdateTime::try_parse(&cursor)).map_err(|mut e| {
                            e.combine(cursor.error("from update_time"));
                            e
                        })?
                {
                    Some(WidgetProperty::UpdateTime(res))
                } else if positioning.is_none()
                    && let Some(res) =
                        res_to_option(Positioning::try_parse(&cursor)).map_err(|mut e| {
                            e.combine(cursor.error("from positioning"));
                            e
                        })?
                {
                    Some(WidgetProperty::Position(res))
                } else if update_fn.is_none()
                    && let Some(res) =
                        res_to_option(UpdateFn::try_parse(&cursor)).map_err(|mut e| {
                            e.combine(cursor.error("from update_fn"));
                            e
                        })?
                {
                    Some(WidgetProperty::UpdateFn(res))
                } else {
                    None
                }
            }
            .ok_or_else(|| {
                cursor.error(format!("Input did not match any widget property {cursor}"))
            })
            .map_err(|mut e| {
                e.combine(input.error("from none"));
                e
            })? {
                WidgetProperty::Config(widget_config) => config = Some(widget_config),
                WidgetProperty::UpdateTime(time) => update_time = Some(time),
                WidgetProperty::Position(position) => positioning = Some(position),
                WidgetProperty::UpdateFn(update) => update_fn = Some(update),
            }
        }
        macro_rules! check_property {
            ($property:ident) => {
                let Some($property) = $property else {
                    return Err(input.error(format!("missing property {}", stringify!($property))));
                };
            };
        }
        check_property!(update_time);
        check_property!(positioning);
        check_property!(update_fn);
        input.advance_to(&cursor);
        return Ok(Ir {
            name,
            config,
            update_time,
            positioning,
            update_fn,
        });
        enum WidgetProperty {
            Config(WidgetConfig),
            UpdateTime(UpdateTime),
            Position(Positioning),
            UpdateFn(UpdateFn),
        }
    }
}

pub enum WidgetConfig {
    Struct(syn::ItemStruct),
    Enum(syn::ItemEnum),
    Type(syn::ItemType),
}

impl std::fmt::Debug for WidgetConfig {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Struct(_) => f.debug_tuple("Struct").finish(),
            Self::Enum(_) => f.debug_tuple("Enum").finish(),
            Self::Type(_) => f.debug_tuple("Type").finish(),
        }
    }
}

impl TryParse for WidgetConfig {
    fn try_parse(input: ParseStream) -> Result<Self, Error> {
        macro_rules! config_checks {
            ($res:expr) => {
                if $res.ident != "Config" {
                    return Err(Error::CompileError(
                        input.error("expected type name to be `Config`"),
                    ));
                }
                if $res.generics.lt_token.is_some() {
                    return Err(Error::CompileError(
                        input.error("`Config` can not have type parameters"),
                    ));
                }
            };
        }
        let fork = input.fork();
        let definition: syn::Item = fork.parse().not_found()?;
        let res = match definition {
            syn::Item::Struct(res) => {
                config_checks!(res);
                WidgetConfig::Struct(res)
            }
            syn::Item::Enum(res) => {
                config_checks!(res);
                WidgetConfig::Enum(res)
            }
            syn::Item::Type(res) => {
                config_checks!(res);
                WidgetConfig::Type(res)
            }
            _ => return Err(Error::CompileError(fork.error("not match"))),
        };
        input.advance_to(&fork);
        Ok(res)
    }
}

pub struct UpdateTime(pub syn::Expr);

impl std::fmt::Debug for UpdateTime {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_tuple("UpdateTime").finish()
    }
}

impl TryParse for UpdateTime {
    fn try_parse(input: ParseStream) -> Result<Self, Error> {
        let name = input.parse::<syn::Ident>().not_found()?;
        if name == "update_time" {
            input.parse::<Token![=]>().compile_error()?;
            let res = input.parse().compile_error()?;
            input.parse::<Token![;]>().compile_error()?;
            Ok(Self(res))
        } else {
            Err(Error::NotFound)
        }
    }
}

pub struct Positioning(pub Box<syn::Expr>);

impl std::fmt::Debug for Positioning {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_tuple("Positioning").finish()
    }
}

impl TryParse for Positioning {
    fn try_parse(input: ParseStream) -> Result<Self, Error> {
        let fork = input.fork();
        let statement = fork.parse::<syn::ExprAssign>().not_found()?;
        fork.parse::<Token![;]>().compile_error()?;
        if statement.left.to_token_stream().to_string() == "positioning" {
            input.advance_to(&fork);
            Ok(Self(statement.right))
        } else {
            Err(Error::NotFound)
        }
    }
}

#[derive(Debug)]
pub struct UpdateFn {
    pub main: Vec<UpdateFnStmt>,
    pub render: Vec<UpdateFnStmt>,
    pub hook_indecies: Vec<u32>,
}

impl UpdateFn {
    pub fn hooks(&self) -> impl Iterator<Item = &Hook> {
        self.hook_indecies
            .iter()
            .map(|i| match &self.main[*i as usize] {
                UpdateFnStmt::HookedBinding(hook) => hook,
                _ => panic!("hook index did not point to a hook"),
            })
    }
    fn try_parse(input: ParseStream) -> ParseResult<Self> {
        let fork = input.fork();
        if fork.parse::<syn::Ident>().not_found()? != "update" {
            return Err(Error::NotFound);
        }
        input.advance_to(&fork);
        input.parse::<Token![=]>().compile_error()?;
        let content = syn::__private::parse_braces(input)
            .map(|braces| braces.content)
            .compile_error()?;
        let mut existing_hook_names = HashSet::new();
        let mut hook_indecies = Vec::new();
        let mut main: Vec<UpdateFnStmt> = Vec::with_capacity(100);
        while !content.is_empty() {
            main.push(match content.parse().compile_error()? {
                UpdateFnStmt::RenderAttr(_) => break,
                UpdateFnStmt::HookedBinding(hook) => {
                    hook_indecies.push(main.len() as u32);
                    if !existing_hook_names.insert(hook.name.to_string()) {
                        return Err(Error::CompileError(syn::Error::new(
                            hook.name.span(),
                            format!("duplicate definition of hooked variable {}", hook.name),
                        )));
                    }
                    UpdateFnStmt::HookedBinding(hook)
                }
                stmt => stmt,
            });
        }
        let mut render_code: Vec<UpdateFnStmt> = Vec::with_capacity(50);
        while !content.is_empty() {
            render_code.push(match content.parse().compile_error()? {
                UpdateFnStmt::RenderAttr(attr) => {
                    return Err(Error::CompileError(syn::Error::new(
                        attr.bracket_token.span.span(),
                        "only one render attribute is allowed",
                    )));
                }
                UpdateFnStmt::HookedBinding(hook) => {
                    return Err(Error::CompileError(syn::Error::new(
                        hook.kw_token.span.span(),
                        "hooked bindings are not allowed in the render section",
                    )));
                }
                stmt => stmt,
            });
        }
        // TODO: handle later
        // if hooks.is_empty() && !render_code.is_empty() {
        //     return Err(Error::CompileError(render_content.error(
        //         "render section is marked, but there are no hooked variables so the render section is unreachable",
        //     )));
        // }
        Ok(UpdateFn {
            main,
            render: render_code,
            hook_indecies,
        })
    }
}

pub enum UpdateFnStmt {
    Normal(syn::Stmt),
    HookedBinding(Hook),
    RenderAttr(RenderAttr),
}

impl std::fmt::Debug for UpdateFnStmt {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Normal(_) => f.debug_tuple("Normal").finish(),
            Self::HookedBinding(arg0) => f.debug_tuple("HookedBinding").field(arg0).finish(),
            Self::RenderAttr(_) => f.debug_tuple("RenderAttr").finish(),
        }
    }
}

impl Parse for UpdateFnStmt {
    fn parse(input: ParseStream) -> syn::Result<Self> {
        match Hook::try_parse(input) {
            Ok(hook) => return Ok(UpdateFnStmt::HookedBinding(hook)),
            Err(Error::CompileError(e)) => return Err(e),
            Err(Error::NotFound) => {}
        };
        match RenderAttr::try_parse(input) {
            Ok(attr) => return Ok(UpdateFnStmt::RenderAttr(attr)),
            Err(Error::CompileError(e)) => return Err(e),
            Err(Error::NotFound) => {}
        };
        match input.parse::<syn::Stmt>() {
            Ok(stmt) => Ok(UpdateFnStmt::Normal(stmt)),
            Err(e) => Err(e),
        }
    }
}

pub struct RenderAttr {
    pound_token: Token![#],
    bracket_token: syn::token::Bracket,
    content: Box<str>,
}

impl TryParse for RenderAttr {
    fn try_parse(input: ParseStream) -> ParseResult<Self> {
        let pound_token = input.parse::<Token![#]>().not_found()?;
        let mut content;
        let bracket_token = match syn::__private::parse_brackets(input) {
            Ok(brackets) => {
                content = brackets.content;
                _ = content;
                brackets.token
            }
            Err(error) => {
                return syn::__private::Err(error).not_found();
            }
        };
        let Ok(ident) = content.step(|t| t.ident().ok_or(content.error(""))) else {
            return Err(Error::NotFound);
        };
        if ident.unraw() != "text_widget" {
            return Err(Error::NotFound);
        }
        match syn::__private::parse_parens(&content) {
            Ok(parens) => {
                content = parens.content;
                _ = content;
                parens.token
            }
            Err(error) => {
                return syn::__private::Err(error).compile_error();
            }
        };
        let ident = content
            .step(|t| t.ident().ok_or(input.error("expected identifier")))
            .compile_error()?;
        Ok(RenderAttr {
            content: ident.unraw().to_string().into(),
            pound_token,
            bracket_token,
        })
    }
}

pub struct Hook {
    pub kw_token: kw::hooked,
    pub name: syn::Ident,
    pub type_annotation: syn::Type,
    pub inital_val: syn::Expr,
}

impl std::fmt::Debug for Hook {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Hook").field("name", &self.name).finish()
    }
}

impl TryParse for Hook {
    fn try_parse(input: ParseStream) -> ParseResult<Self> {
        let kw_token = input.parse::<kw::hooked>().not_found()?;
        let name = input
            .step(|t| {
                t.ident()
                    .ok_or_else(|| input.error("Invalid variable name for hooked binding"))
            })
            .compile_error()?;
        input
            .parse::<Token![:]>()
            .map_err(|_| input.error("missign type for `hooked` item"))
            .compile_error()?;
        let type_annotation = input.parse::<syn::Type>().compile_error()?;
        input.parse::<Token![=]>().compile_error()?;
        let right = input.parse::<syn::Expr>().compile_error()?;
        input.parse::<Token![;]>().compile_error()?;
        Ok(Self {
            kw_token,
            name,
            type_annotation,
            inital_val: right,
        })
    }
}

mod kw {
    syn::custom_keyword!(hooked);
}
