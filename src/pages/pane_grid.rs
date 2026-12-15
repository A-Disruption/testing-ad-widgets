//! `pane_grid` — a splittable, draggable, resizable layout.

use iced::Widget;
use iced::widget::pane_grid::{self, Axis, DragEvent, ResizeEvent};
use iced::widget::{button, column, container, row, space, text};
use iced::{Center, Element, Fill, Task};

use material_theme::container as m3_container;
use material_theme::{button as m3_button, pane_grid as m3_pane_grid, scheme_for};

use crate::ui::section;

#[derive(Debug, Clone)]
pub enum Message {
    Split(Axis, pane_grid::Pane),
    Close(pane_grid::Pane),
    Dragged(DragEvent),
    Resized(ResizeEvent),
}

/// What each pane holds. A real app would put a document here; the showcase
/// only needs something that tells the panes apart.
#[derive(Debug)]
pub struct Pane {
    index: usize,
}

#[derive(Debug)]
pub struct State {
    panes: pane_grid::State<Pane>,
    next: usize,
}

impl Default for State {
    fn default() -> Self {
        let (mut panes, first) = pane_grid::State::new(Pane { index: 1 });

        // Two splits so the page opens on something that already shows what the
        // widget is for, rather than one undivided rectangle.
        if let Some((second, _)) = panes.split(Axis::Vertical, first, Pane { index: 2 }) {
            let _ = panes.split(Axis::Horizontal, second, Pane { index: 3 });
        }

        Self { panes, next: 4 }
    }
}

impl State {
    pub fn update(&mut self, message: Message) -> Task<Message> {
        match message {
            Message::Split(axis, pane) => {
                if self
                    .panes
                    .split(axis, pane, Pane { index: self.next })
                    .is_some()
                {
                    self.next += 1;
                }
            }

            Message::Close(pane) => {
                // Closing the last pane would leave the grid with nothing to
                // draw and no way to get a pane back.
                if self.panes.len() > 1 {
                    let _ = self.panes.close(pane);
                }
            }

            Message::Dragged(DragEvent::Dropped { pane, target }) => {
                self.panes.drop(pane, target);
            }

            Message::Dragged(_) => {}

            Message::Resized(ResizeEvent { split, ratio }) => {
                self.panes.resize(split, ratio);
            }
        }

        Task::none()
    }

    pub fn view(&self) -> Element<'_, Message> {
        let can_close = self.panes.len() > 1;

        let grid = iced::widget::pane_grid(&self.panes, move |pane, state, _is_maximized| {
            let title = pane_grid::TitleBar::new(text(format!("Pane {}", state.index)).size(13))
                .controls(pane_grid::Controls::new(
                    row![
                        control("split |", Message::Split(Axis::Vertical, pane)),
                        control("split —", Message::Split(Axis::Horizontal, pane)),
                        if can_close {
                            control("×", Message::Close(pane))
                        } else {
                            space().width(0).boxed()
                        },
                    ]
                    .spacing(4)
                    .align_y(Center),
                ))
                .padding([4, 8])
                .style(|theme: &iced::Theme| container::Style {
                    background: Some(scheme_for(theme).surface_container_high.into()),
                    text_color: Some(scheme_for(theme).on_surface),
                    ..container::Style::default()
                });

            pane_grid::Content::new(
                container(
                    text("Drag the title bar onto another pane to swap them.\nDrag a border to resize.")
                        .size(12),
                )
                .padding(12),
            )
            .title_bar(title)
            .style(m3_container::outlined_card)
        })
        .spacing(6)
        .on_drag(Message::Dragged)
        .on_resize(8, Message::Resized)
        .style(m3_pane_grid::default);

        column![section(
            "Pane grid",
            "Panes split, swap, resize, and close. The layout is a tree the app \
             owns — the widget reports gestures and you apply them.",
            container(grid).height(360).width(Fill),
        )]
        .spacing(16)
        .boxed()
    }
}

fn control<'a>(label: &'a str, message: Message) -> Element<'a, Message> {
    button(text(label).size(11))
        .padding([2, 6])
        .style(m3_button::text)
        .on_press(message)
        .boxed()
}
