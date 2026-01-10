use iced::{
    Element,
    widget::{button, column, container, row, text, text_input},
};

use crate::{State, models::app::Request};

#[derive(Debug, Clone)]
pub enum RequestPaneMessage {
    InputChanged(String),
    NewButtonPressed,
}

#[derive(Clone, Default)]
pub struct RequestPaneState {
    search_query: String,
}

impl RequestPaneState {
    pub fn view(&self, state: &State) -> Element<'_, RequestPaneMessage> {
        let content = column![
            row![
                text_input("Search", &self.search_query).on_input(RequestPaneMessage::InputChanged),
                button("+").on_press(RequestPaneMessage::NewButtonPressed),
            ],
            column(state.requests.iter().map(|req| self.request_card(req))),
        ];

        container(content).style(container::bordered_box).into()
    }

    fn request_card(&self, request: &Request) -> Element<'_, RequestPaneMessage> {
        container(text(request.name.clone())).into()
    }

    pub fn update(&mut self, message: RequestPaneMessage) {
        match message {
            RequestPaneMessage::InputChanged(x) => {
                self.search_query = x;
            }
            RequestPaneMessage::NewButtonPressed => {}
        }
    }
}
