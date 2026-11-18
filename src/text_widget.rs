use std::{cell::Cell, ops::Deref};

use crate::widget::{Pixel, TextPosition};

struct TextSettings {
    size: f32,
    color: Pixel,
    position: TextPosition,
}

impl Default for TextSettings {
    fn default() -> Self {
        Self {
            size: 12.,
            color: Pixel::WHITE,
            position: TextPosition::Center,
        }
    }
}

struct RenderFunctions;

impl RenderFunctions {
    fn draw_text(block: &mut crate::widget::DrawableBlock) -> impl FnMut(&str, TextSettings) {
        |content: &str, settings: TextSettings| {
            block.draw_text(content, settings.size, settings.position, settings.color);
        }
    }
}

struct HookedVar<'a, T: PartialEq> {
    var: &'a mut T,
    changed: &'a Cell<bool>,
}

impl<'a, T: PartialEq> AsRef<T> for HookedVar<'a, T> {
    fn as_ref(&self) -> &T {
        &self.var
    }
}

impl<'a, T: PartialEq> Deref for HookedVar<'a, T> {
    type Target = T;
    fn deref(&self) -> &Self::Target {
        self.var
    }
}

impl<'a, T: PartialEq> HookedVar<'a, T> {
    fn new(var: &'a mut T, changed: &'a Cell<bool>) -> Self {
        Self { var, changed }
    }
    fn set(&mut self, val: T) {
        if val != *self.var {
            self.changed.set(true);
            *self.var = val
        }
    }
}

fn get_ram_usage() -> usize {
    todo!()
}

//example
/*
#[text_widget]
Ram {
    pub struct Config {
        postfix: &'static str
    }
    update_time = 1000ms
    positioning = Positioning::LeftAlign {width: 100}
    update: {
        use super::get_ram_usage;
        hooked usage: usize = 0;
        usage.set(get_ram_usage())
        #[widget(render)]
        draw_text(ram_usage_to_str(*usage, postfix), TextSettings::default())
    }
}

//expands to

*/

mod ram {
    use crate::{
        text_widget::{HookedVar, RenderFunctions, TextSettings},
        widget::Widget,
    };

    pub struct Config {
        postfix: &'static str,
    }
    struct HookedVars {
        usage: usize,
    }
    struct State {
        config: Config,
        vars: HookedVars,
    }
    impl Widget for State {
        fn name(&self) -> &'static str {
            "ram"
        }
        fn postioning(&self, _: common::Vec2) -> crate::widget::Positioning {
            crate::widget::Positioning::LeftAlign { width: 100 }
        }
        fn update_time(&self) -> std::time::Duration {
            std::time::Duration::from_millis(1000)
        }
        fn redraw(&mut self, block: &mut crate::widget::DrawableBlock) -> anyhow::Result<()> {
            //config
            let postfix = self.config.postfix;

            //functions
            let draw_text = RenderFunctions::draw_text(block);

            //hook variable
            let changed = std::cell::Cell::new(false);

            // user code begins
            use super::get_ram_usage;
            let usage = HookedVar::new(&mut self.vars.usage, &changed);
            usage.set(get_ram_usage());

            //#[widget(render)] expansion
            if !changed.get() {
                return Ok(());
            }

            //render section
            draw_text(ram_usage_to_str(*usage), TextSettings::default());
            Ok(())
        }
    }
    pub fn new(config: Config) -> Box<dyn Widget> {
        Box::new(State {
            vars: HookedVars { usage: 0 },
            config,
        })
    }
}
