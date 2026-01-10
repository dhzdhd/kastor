use iced::{
    Element,
    widget::{container, text},
};

use crate::{Message, State};

pub fn output_pane(state: &State) -> Element<'_, Message> {
    let content = text("Output");

    container(content).style(style::custom_bordered_box).into()
}

mod style {
    use iced::{Border, Color, Theme, widget::container};

    pub fn custom_bordered_box(_theme: &Theme) -> container::Style {
        container::Style {
            border: Border {
                radius: 0.0.into(),
                width: 1.0,
                color: Color::from_rgb(0.3, 0.3, 0.3),
            },
            ..Default::default()
        }
    }
}
