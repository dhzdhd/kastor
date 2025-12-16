use iced::{
    Element,
    widget::{container, text},
};

use crate::{Message, State};

fn request_pane(state: &State) -> Element<'_, Message> {
    container(text("")).into()
}
