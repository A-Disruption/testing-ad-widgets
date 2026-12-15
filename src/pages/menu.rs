//! `widgets::menu`.

use iced::Widget;
use iced::widget::{column, container, row, space, text};
use iced::time::Duration;
use iced::{Center, Element, Fill, Task};

use widgets::anchor::{Align, Side};
use widgets::animation::Motion;
use widgets::lucide::{self, Icon};
use widgets::menu::{CheckSide, Item, Menu, item, menu, menu_bar, separator, submenu, toggle};

use material_theme::container as m3_container;

use crate::m3;
use crate::ui::section;

#[derive(Debug, Clone)]
pub enum Message {
    Chose(&'static str),
    ToggleWrap,
    ToggleMinimap,
    SetIndent(u8),
}

#[derive(Debug)]
pub struct State {
    last: Option<&'static str>,
    word_wrap: bool,
    minimap: bool,
    indent: u8,
}

impl Default for State {
    fn default() -> Self {
        Self {
            last: None,
            word_wrap: true,
            minimap: false,
            indent: 4,
        }
    }
}

impl State {
    pub fn update(&mut self, message: Message) -> Task<Message> {
        match message {
            Message::Chose(label) => self.last = Some(label),
            Message::ToggleWrap => self.word_wrap = !self.word_wrap,
            Message::ToggleMinimap => self.minimap = !self.minimap,
            Message::SetIndent(width) => self.indent = width,
        }

        Task::none()
    }

    pub fn view(&self) -> Element<'_, Message> {
        column![
            section(
                "In the title bar",
                "The File and View menus at the top of this window are the same \
                 widget. They work in a caption region because a menu claims the \
                 press on its own trigger, so the frame's drag handler never \
                 sees it.",
                text("Look up ↑").size(13),
            ),
            section(
                "Menu bar",
                "Grouping menus into a bar is what makes them hand over: with \
                 one open, sliding onto another trigger opens it, and the arrow \
                 keys walk between them.",
                bar(container(
                    menu_bar(vec![self.file_menu(), self.edit_menu(), self.view_menu()])
                        .spacing(2.0),
                )),
            ),
            section(
                "Gutters and alignment",
                "Every row measures at the width of its own content, then fills \
                 to the widest row in the panel — which is what lets a shortcut \
                 pushed right by a fluid space line up down the column. The \
                 checkmark gutter is sized once for the whole panel, so labels \
                 stay aligned whichever rows happen to be checked.",
                bar(row![
                    self.view_menu_element(),
                    self.trailing_check_menu(),
                    icon_menu(),
                ]
                .spacing(8)),
            ),
            section(
                "Placement",
                "A menu opens on the side you ask for and flips when there is \
                 no room. `Align::End` is what keeps the cog menu in the title \
                 bar from opening off the right edge of the window.",
                bar(row![
                    placed("Below / Start", Side::Bottom, Align::Start),
                    placed("Below / Center", Side::Bottom, Align::Center),
                    placed("Below / End", Side::Bottom, Align::End),
                    placed("Right", Side::Right, Align::Start),
                    placed("Above", Side::Top, Align::Start),
                ]
                .spacing(8)),
            ),
            section(
                "Nesting and flipping",
                "Four levels deep, anchored at the right — every level after \
                 the first flips to the left rather than covering its parent.",
                bar(row![space().width(Fill), deep_menu()]),
            ),
            section(
                "Motion",
                "The open transition is configurable per menu, and can be \
                 turned off entirely — a menu with `no_animation` never \
                 schedules a frame.",
                bar(row![
                    motion_menu("Quick", Motion::QUICK),
                    motion_menu("Smooth, 600ms", Motion::SMOOTH.duration(Duration::from_millis(600)).slide(24.0)),
                    no_motion_menu(),
                ]
                .spacing(8)),
            ),
            section(
                "Result",
                "What the menus above reported.",
                text(match self.last {
                    Some(label) => format!("chose: {label}"),
                    None => "nothing chosen yet".to_owned(),
                }),
            ),
        ]
        .spacing(16)
        .boxed()
    }

    fn file_menu(&self) -> Menu<'_, Message> {
        menu(
            text("File"),
            vec![
                shortcut("New", "Ctrl+N").icon(lucide::icon(Icon::FilePlus)),
                shortcut("Open…", "Ctrl+O").icon(lucide::icon(Icon::FolderOpen)),
                submenu(
                    text("Open Recent"),
                    vec![
                        item(text("project-alpha.iced")).on_press(Message::Chose("project-alpha")),
                        item(text("a-much-longer-file-name.iced"))
                            .on_press(Message::Chose("longer-name")),
                        separator(),
                        item(text("Clear")).on_press(Message::Chose("clear recent")),
                    ],
                ),
                separator(),
                shortcut("Save", "Ctrl+S").icon(lucide::icon(Icon::Save)),
                item(text("Save As…")).enabled(false),
                separator(),
                shortcut("Quit", "Ctrl+Q"),
            ],
        )
        .style(m3::menu::material)
    }

    fn edit_menu(&self) -> Menu<'_, Message> {
        menu(
            text("Edit"),
            vec![
                shortcut("Undo", "Ctrl+Z"),
                shortcut("Redo", "Ctrl+Shift+Z"),
                separator(),
                shortcut("Cut", "Ctrl+X").icon(lucide::icon(Icon::Scissors)),
                shortcut("Copy", "Ctrl+C").icon(lucide::icon(Icon::Copy)),
                shortcut("Paste", "Ctrl+V").icon(lucide::icon(Icon::Clipboard)),
            ],
        )
        .style(m3::menu::material)
    }

    fn view_menu(&self) -> Menu<'_, Message> {
        menu(
            text("View"),
            vec![
                toggle(text("Word Wrap"), self.word_wrap).on_press(Message::ToggleWrap),
                toggle(text("Minimap"), self.minimap).on_press(Message::ToggleMinimap),
                separator(),
                // No check and no icon: the label still lines up with the rows
                // above, because the gutter is sized for the whole panel.
                item(text("Reset Layout")).on_press(Message::Chose("reset layout")),
                submenu(
                    text("Indent Width"),
                    vec![
                        toggle(text("2 spaces"), self.indent == 2).on_press(Message::SetIndent(2)),
                        toggle(text("4 spaces"), self.indent == 4).on_press(Message::SetIndent(4)),
                        toggle(text("8 spaces"), self.indent == 8).on_press(Message::SetIndent(8)),
                    ],
                ),
            ],
        )
        .style(m3::menu::material)
    }

    fn view_menu_element(&self) -> Element<'_, Message> {
        self.view_menu().boxed()
    }

    /// The same rows with the checkmark in the trailing gutter instead.
    fn trailing_check_menu(&self) -> Element<'_, Message> {
        menu(
            text("Trailing checks"),
            vec![
                toggle(text("Word Wrap"), self.word_wrap).on_press(Message::ToggleWrap),
                toggle(text("Minimap"), self.minimap).on_press(Message::ToggleMinimap),
                separator(),
                item(text("Reset Layout")).on_press(Message::Chose("reset layout")),
            ],
        )
        .check_side(CheckSide::Trailing)
        .style(m3::menu::material)
        .boxed()
    }
}

/// A strip for the examples to open into, so a panel has somewhere to go that
/// is not straight over the next section.
fn bar<'a>(content: impl Widget<Message> + 'a) -> Element<'a, Message> {
    container(
        column![
            container(content.boxed()).width(Fill),
            space().height(160),
        ]
        .width(Fill),
    )
    .padding(8)
    .width(Fill)
    .style(m3_container::filled_card)
    .boxed()
}

/// A row whose trailing shortcut is pushed right by a fluid space.
fn shortcut<'a>(label: &'static str, keys: &'static str) -> Item<'a, Message> {
    item(
        row![text(label), space().width(Fill), text(keys).size(12)]
            .spacing(24)
            .align_y(Center),
    )
    .on_press(Message::Chose(label))
}

fn icon_menu<'a>() -> Element<'a, Message> {
    menu(
        text("Icons"),
        vec![
            item(text("New")).icon(lucide::icon(Icon::FilePlus)).on_press(Message::Chose("new")),
            item(text("Save")).icon(lucide::icon(Icon::Save)).on_press(Message::Chose("save")),
            item(text("Settings"))
                .icon(lucide::icon(Icon::Settings))
                .on_press(Message::Chose("settings")),
            separator(),
            // No icon, but still aligned with the rows above it.
            item(text("About")).on_press(Message::Chose("about")),
        ],
    )
    .style(m3::menu::material)
    .boxed()
}

fn placed<'a>(label: &'a str, side: Side, align: Align) -> Element<'a, Message> {
    menu(
        text(label),
        vec![
            item(text("Short")).on_press(Message::Chose("short")),
            item(text("A considerably longer entry")).on_press(Message::Chose("long")),
            separator(),
            item(text("Tail")).on_press(Message::Chose("tail")),
        ],
    )
    .side(side)
    .align(align)
    .min_width(200.0)
    .style(m3::menu::material)
    .boxed()
}

fn deep_menu<'a>() -> Element<'a, Message> {
    menu(
        text("Four levels"),
        vec![
            item(text("Level one")).on_press(Message::Chose("level one")),
            submenu(
                text("Level two"),
                vec![
                    item(text("Two: a")).on_press(Message::Chose("two a")),
                    submenu(
                        text("Level three"),
                        vec![
                            item(text("Three: a")).on_press(Message::Chose("three a")),
                            submenu(
                                text("Level four"),
                                vec![
                                    item(text("Four: a")).on_press(Message::Chose("four a")),
                                    item(text("Four: b")).on_press(Message::Chose("four b")),
                                ],
                            ),
                        ],
                    ),
                ],
            ),
        ],
    )
    .style(m3::menu::material)
    .boxed()
}

fn motion_menu<'a>(label: &'a str, motion: Motion) -> Element<'a, Message> {
    menu(
        text(label),
        vec![
            item(text("First")).on_press(Message::Chose("first")),
            item(text("Second")).on_press(Message::Chose("second")),
        ],
    )
    .motion(motion)
    .min_width(160.0)
    .style(m3::menu::material)
    .boxed()
}

fn no_motion_menu<'a>() -> Element<'a, Message> {
    menu(
        text("No animation"),
        vec![
            item(text("First")).on_press(Message::Chose("first")),
            item(text("Second")).on_press(Message::Chose("second")),
        ],
    )
    .no_animation()
    .min_width(160.0)
    .style(m3::menu::material)
    .boxed()
}
