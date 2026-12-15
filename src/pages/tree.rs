//! `widgets::tree`.

use std::collections::HashSet;

use iced::Widget;
use iced::widget::{column, container, text};
use iced::{Element, Task, Theme};

use widgets::lucide::{self, Icon};
use widgets::tree::{DropInfo, DropPosition, StyleFn, branch, tree};

use material_theme::container as m3_container;

use crate::m3;
use crate::ui::section;

#[derive(Debug, Clone)]
pub enum Message {
    Selected(HashSet<usize>),
    Dropped(DropInfo),
    Toggled(usize, bool),
}

#[derive(Debug, Default)]
pub struct State {
    selected: HashSet<usize>,
    last_drop: Option<String>,
    last_toggle: Option<String>,
}

impl State {
    pub fn update(&mut self, message: Message) -> Task<Message> {
        match message {
            Message::Selected(selected) => self.selected = selected,

            Message::Dropped(info) => {
                let verb = match info.position {
                    DropPosition::Before => "before",
                    DropPosition::After => "after",
                    DropPosition::Into => "into",
                };

                // The tree reports the gesture; rearranging the data is the
                // app's job, exactly as with sorting a table.
                self.last_drop = Some(format!(
                    "{:?} dropped {verb} {:?}",
                    info.dragged_ids, info.target_id
                ));
            }

            Message::Toggled(id, expanded) => {
                self.last_toggle = Some(format!(
                    "branch {id} {}",
                    if expanded { "expanded" } else { "collapsed" }
                ));
            }
        }

        Task::none()
    }

    pub fn view(&self) -> Element<'_, Message> {
        let mut selected: Vec<usize> = self.selected.iter().copied().collect();
        selected.sort_unstable();

        column![
            section(
                "Hierarchy",
                "Branches nest arbitrarily and keep their own expansion state, \
                 so the app does not have to mirror the tree's shape. Drag a \
                 branch onto another to reorder it — the widget runs the \
                 gesture and reports where it landed.",
                container(
                    tree(vec![
                        branch(text("Fruit"))
                            .with_id(1)
                            .accepts_drops()
                            .with_children(vec![
                                branch(text("Strawberries")).with_id(2),
                                branch(text("Blueberries")).with_id(3),
                                branch(text("Citrus"))
                                    .with_id(4)
                                    .accepts_drops()
                                    .with_children(vec![
                                        branch(text("Oranges")).with_id(5),
                                        branch(text("Lemons")).with_id(6),
                                    ]),
                            ]),
                        branch(text("Vegetables"))
                            .with_id(7)
                            .accepts_drops()
                            .with_children(vec![
                                branch(text("Carrots")).with_id(8),
                                branch(text("Broccoli")).with_id(9),
                            ]),
                        // A branch holds an arbitrary element, not just a
                        // label — so a row of controls works as a node.
                        branch(
                            iced::widget::row![
                                lucide::icon(Icon::Settings).size(14),
                                text("Settings"),
                            ]
                            .spacing(8)
                            .align_y(iced::Center),
                        )
                        .with_id(10),
                    ])
                    .on_select(Message::Selected)
                    .on_drop(Message::Dropped)
                    .on_toggle(Message::Toggled)
                    .class(Box::new(m3::tree::material) as StyleFn<'_, Theme>)
                    .width(360),
                )
                .padding(12)
                .style(m3_container::filled_card),
            ),
            section(
                "Reported",
                "Selection, drops, and expansion, as the widget reports them.",
                column![
                    text(format!("selected: {selected:?}")),
                    text(format!(
                        "last drop: {}",
                        self.last_drop.as_deref().unwrap_or("—")
                    )),
                    text(format!(
                        "last toggle: {}",
                        self.last_toggle.as_deref().unwrap_or("—")
                    )),
                ]
                .spacing(4),
            ),
        ]
        .spacing(16)
        .boxed()
    }
}
