use iced::{
    Element,
    widget::{container, text},
};

use crate::{Message, State};

pub fn execution_pane(state: &State) -> Element<'_, Message> {
    let content = text("Execution");

    container(content).style(container::bordered_box).into()
}
