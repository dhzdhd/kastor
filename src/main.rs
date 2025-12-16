use iced::Length::Fill;
use iced::widget::pane_grid::Configuration;
use iced::widget::{button, container, grid, pane_grid, row, text};
use iced::{Element, Length};

mod models;
mod panes;

use panes::Panes;

use crate::models::app::Request;

#[derive(Debug, Clone)]
enum Message {
    PaneDragged(pane_grid::DragEvent),
    PaneResized(pane_grid::ResizeEvent),
}

enum Screen {
    Home,
    Settings,
}

struct State {
    screen: Screen,
    panes: pane_grid::State<Panes>,
    requests: Vec<Request>,
}

impl Default for State {
    fn default() -> Self {
        Self {
            screen: Screen::Home,
            requests: Vec::new(),
            panes: pane_grid::State::with_configuration(Configuration::Split {
                axis: pane_grid::Axis::Vertical,
                ratio: 0.3,
                a: Box::new(Configuration::Pane(Panes::RequestPane)),
                b: Box::new(Configuration::Split {
                    axis: pane_grid::Axis::Vertical,
                    ratio: 0.5,
                    a: Box::new(Configuration::Pane(Panes::ExecutionPane)),
                    b: Box::new(Configuration::Pane(Panes::OutputPane)),
                }),
            }),
        }
    }
}

fn view(state: &State) -> Element<'_, Message> {
    let content = pane_grid(&state.panes, |pane, state, is_maximized| match state {
        Panes::RequestPane => text("Request").into(),
        Panes::ExecutionPane => text("Execution").into(),
        Panes::OutputPane => text("Output").into(),
    })
    .on_drag(Message::PaneDragged)
    .on_resize(10, Message::PaneResized)
    .spacing(20)
    .height(Fill);

    container(content)
        .width(Length::Fill)
        .height(Length::Fill)
        .into()
}

fn update(state: &mut State, message: Message) {
    match message {
        Message::PaneResized(pane_grid::ResizeEvent { split, ratio }) => {
            state.panes.resize(split, ratio);
        }
        Message::PaneDragged(pane_grid::DragEvent::Dropped { pane, target }) => {
            state.panes.drop(pane, target);
        }
        _ => (),
    }
}

pub fn main() -> iced::Result {
    iced::run(update, view)
}

mod style {}
