use std::time::Duration;

use anyhow::Context;
use common::*;

use crate::widget::{Pixel, Positioning, TextPosition, Widget};

#[derive(PartialEq, Clone)]
pub struct Text {
    position: TextPosition,
    color: Pixel,
    size: f32,
    content: Box<str>,
}

#[derive(PartialEq, Clone)]
pub struct TextWidgetState {
    text: Vec<Text>,
    bg_color: Pixel,
}

impl Default for TextWidgetState {
    fn default() -> Self {
        Self {
            text: Default::default(),
            bg_color: Pixel::rgb(0x20, 0x20, 0x20),
        }
    }
}

pub trait TextWidget {
    fn update(&mut self, state: &mut TextWidgetState);
    ///How the widget wants to be placed
    fn postioning(&self, bar_size: Vec2) -> Positioning;
    ///Time between updates of this widget.
    ///The actual time between widget updates may be longer.
    ///Values below 100ms are not recomended.
    fn update_time(&self) -> Duration {
        Duration::from_millis(1000)
    }
    fn name(&self) -> &'static str;
}

struct TextWidgetWrapper<T: TextWidget> {
    user_data: T,
    state: TextWidgetState,
}

impl<T: TextWidget> From<T> for TextWidgetWrapper<T> {
    fn from(value: T) -> Self {
        TextWidgetWrapper {
            user_data: value,
            state: TextWidgetState::default(),
        }
    }
}

impl<T: TextWidget> Widget for TextWidgetWrapper<T> {
    fn name(&self) -> &'static str {
        TextWidget::name(&self.user_data)
    }
    fn redraw(&mut self, block: &mut crate::widget::DrawableBlock) -> anyhow::Result<()> {
        let mut new_state = self.state.clone();
        TextWidget::update(&mut self.user_data, &mut new_state);
        if new_state == self.state {
            return Ok(());
        }
        self.state = new_state;
        block.set_bg_color(self.state.bg_color);
        for (i, text) in self.state.text.iter().enumerate() {
            block
                .draw_text(&text.content, text.size, text.position.clone(), text.color)
                .context(format!("drawing text {i}"))?;
        }
        block.damage = Rect::from_0_0(block.block.size);
        Ok(())
    }
    fn postioning(&self, bar_size: Vec2) -> Positioning {
        TextWidget::postioning(&self.user_data, bar_size)
    }
    fn update_time(&self) -> Duration {
        TextWidget::update_time(&self.user_data)
    }
}
