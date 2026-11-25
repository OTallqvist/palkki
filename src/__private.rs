use crate::widget::Pixel;
use std::cell::Cell;
use std::cell::RefCell;
use std::ops::Deref;

pub use super::Rect;
pub use super::TextSettings;
pub use super::Vec2;
pub use super::widget::DrawableBlock;
pub use super::widget::Positioning;
pub use super::widget::Widget;
pub struct RenderFunctions;

pub struct HookedVar<'a, T: PartialEq> {
    var: &'a mut T,
    _changed: &'a Cell<bool>,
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
    pub fn new(var: &'a mut T, _changed: &'a Cell<bool>) -> Self {
        Self { var, _changed }
    }
    pub fn set(&mut self, val: T) {
        if val != *self.var {
            self._changed.set(true);
            *self.var = val
        }
    }
}

impl RenderFunctions {
    pub fn draw_text(
        block: &RefCell<&mut DrawableBlock>,
    ) -> impl Fn(&str, TextSettings) -> anyhow::Result<()> {
        |content, settings| Ok(block.borrow_mut().draw_text(content, settings)?)
    }
    pub fn set_bg_color(
        block: &RefCell<&mut DrawableBlock>,
    ) -> impl Fn(Pixel) -> anyhow::Result<()> {
        |color| Ok(block.borrow_mut().set_bg_color(color))
    }
}
