//! The showcase pages and the routing between them.
//!
//! Each page module exposes the same shape, so adding one is a single file plus
//! three lines here:
//!
//! - `State` — whatever that page needs to keep between frames. Pages with
//!   nothing to keep have no `State` and a free `view` function.
//! - `Message` — the page's own messages, wrapped by [`Message`] below so no
//!   page has to know about any other.
//! - `update` / `view`.

pub mod buttons;
pub mod collapsible;
pub mod color_picker;
pub mod containers;
pub mod date_picker;
pub mod layers;
pub mod media;
pub mod menu;
pub mod pane_grid;
pub mod pickers;
pub mod popover;
pub mod table;
pub mod text;
pub mod text_input;
pub mod toast;
pub mod toggles;
pub mod tree;
pub mod values;

use iced::Widget;
use iced::{Element, Task};

/// One entry in the sidebar.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Page {
    // Custom widgets, from the `widgets` crate.
    Menu,
    Tree,
    Collapsible,
    Popover,
    Layers,
    Toast,
    DatePicker,
    ColorPicker,
    /// Lives in its own crate for now, but it is one of the custom widgets.
    Table,

    // iced's own widgets.
    Buttons,
    Text,
    TextInput,
    Toggles,
    Values,
    Pickers,
    Containers,
    PaneGrid,
    Media,
}

impl Page {
    /// The sidebar, in order. The section headings are the crate boundaries,
    /// which is the distinction someone browsing this actually cares about.
    pub const SECTIONS: &'static [(&'static str, &'static [Page])] = &[
        (
            "Custom Widgets",
            &[
                Page::Menu,
                Page::Tree,
                Page::Collapsible,
                Page::Popover,
                Page::Layers,
                Page::Toast,
                Page::DatePicker,
                Page::ColorPicker,
                Page::Table,
            ],
        ),
        (
            "Built-in Widgets",
            &[
                Page::Buttons,
                Page::Text,
                Page::TextInput,
                Page::Toggles,
                Page::Values,
                Page::Pickers,
                Page::Containers,
                Page::PaneGrid,
                Page::Media,
            ],
        ),
    ];

    pub fn title(self) -> &'static str {
        match self {
            Page::Menu => "Menu",
            Page::Tree => "Tree",
            Page::Collapsible => "Collapsible",
            Page::Popover => "Popover",
            Page::Layers => "Layer, Dialog & Sheet",
            Page::Toast => "Toast",
            Page::DatePicker => "Date Picker",
            Page::ColorPicker => "Color Picker",
            Page::Table => "Advanced Table",
            Page::Buttons => "Button",
            Page::Text => "Text",
            Page::TextInput => "Text Input & Editor",
            Page::Toggles => "Checkbox, Radio & Toggler",
            Page::Values => "Slider & Progress",
            Page::Pickers => "Pick List & Combo Box",
            Page::Containers => "Container, Scrollable & Rule",
            Page::PaneGrid => "Pane Grid",
            Page::Media => "Image & SVG",
        }
    }

    /// The one-line blurb under the page heading.
    pub fn blurb(self) -> &'static str {
        match self {
            Page::Menu => {
                "Intrinsic uniform row widths, gutters for icons and checkmarks, \
                 nested submenus, and edge flipping."
            }
            Page::Tree => "Hierarchies with drag-and-drop reordering and multi-selection.",
            Page::Collapsible => "Disclosure sections, standalone or in an accordion group.",
            Page::Popover => "Anchored surfaces on click or hover, with a safe corridor.",
            Page::Layers => "Modal dialogs, sheets, and free-floating layers over the app.",
            Page::Toast => "Transient notifications, stacked at any corner.",
            Page::DatePicker => "A calendar overlay for one date or a range, optionally with a time.",
            Page::ColorPicker => {
                "A colour overlay with HSL/HSV/RGB sliders, hex entry, swatches,                  and a WCAG contrast page."
            }
            Page::Table => {
                "Multi-level headers, frozen columns, sorting, reordering, \
                 row/column/cell selection, and conditional cell styling."
            }
            Page::Buttons => "The five Material 3 button styles, over iced's own.",
            Page::Text => "Sizes, weights, alignment, and shaping.",
            Page::TextInput => "Single-line fields and the multi-line editor.",
            Page::Toggles => "The three boolean controls.",
            Page::Values => "Continuous and stepped value controls.",
            Page::Pickers => "Selecting one of many, by list or by search.",
            Page::Containers => "Surfaces, scrolling, and separators.",
            Page::PaneGrid => "Splittable, draggable, resizable panes.",
            Page::Media => "Raster and vector images.",
        }
    }
}

/// Every page's messages, wrapped so pages stay independent of each other.
#[derive(Debug, Clone)]
pub enum Message {
    Menu(menu::Message),
    Tree(tree::Message),
    Collapsible(collapsible::Message),
    Popover(popover::Message),
    Layers(layers::Message),
    Toast(toast::Message),
    DatePicker(date_picker::Message),
    ColorPicker(color_picker::Message),
    Table(table::Message),
    Buttons(buttons::Message),
    TextInput(text_input::Message),
    Toggles(toggles::Message),
    Values(values::Message),
    Pickers(pickers::Message),
    Containers(containers::Message),
    PaneGrid(pane_grid::Message),
}

/// The state of every page, held for the life of the app so a page remembers
/// what you did to it when you navigate away and back.
#[derive(Debug)]
pub struct State {
    pub menu: menu::State,
    pub tree: tree::State,
    pub collapsible: collapsible::State,
    pub popover: popover::State,
    pub layers: layers::State,
    pub toast: toast::State,
    pub date_picker: date_picker::State,
    pub color_picker: color_picker::State,
    pub table: table::State,
    pub buttons: buttons::State,
    pub text_input: text_input::State,
    pub toggles: toggles::State,
    pub values: values::State,
    pub pickers: pickers::State,
    pub containers: containers::State,
    pub pane_grid: pane_grid::State,
}

impl Default for State {
    fn default() -> Self {
        Self {
            menu: menu::State::default(),
            tree: tree::State::default(),
            collapsible: collapsible::State::default(),
            popover: popover::State::default(),
            layers: layers::State::default(),
            toast: toast::State::default(),
            date_picker: date_picker::State::default(),
            color_picker: color_picker::State::default(),
            table: table::State::default(),
            buttons: buttons::State::default(),
            text_input: text_input::State::default(),
            toggles: toggles::State::default(),
            values: values::State::default(),
            pickers: pickers::State::default(),
            containers: containers::State::default(),
            pane_grid: pane_grid::State::default(),
        }
    }
}

impl State {
    pub fn update(&mut self, message: Message) -> Task<Message> {
        match message {
            Message::Menu(message) => self.menu.update(message).map(Message::Menu),
            Message::Tree(message) => self.tree.update(message).map(Message::Tree),
            Message::Collapsible(message) => {
                self.collapsible.update(message).map(Message::Collapsible)
            }
            Message::Popover(message) => self.popover.update(message).map(Message::Popover),
            Message::Layers(message) => self.layers.update(message).map(Message::Layers),
            Message::Toast(message) => self.toast.update(message).map(Message::Toast),
            Message::DatePicker(message) => {
                self.date_picker.update(message).map(Message::DatePicker)
            }
            Message::ColorPicker(message) => {
                self.color_picker.update(message).map(Message::ColorPicker)
            }
            Message::Table(message) => self.table.update(message).map(Message::Table),
            Message::Buttons(message) => self.buttons.update(message).map(Message::Buttons),
            Message::TextInput(message) => self.text_input.update(message).map(Message::TextInput),
            Message::Toggles(message) => self.toggles.update(message).map(Message::Toggles),
            Message::Values(message) => self.values.update(message).map(Message::Values),
            Message::Pickers(message) => self.pickers.update(message).map(Message::Pickers),
            Message::Containers(message) => self.containers.update(message).map(Message::Containers),
            Message::PaneGrid(message) => self.pane_grid.update(message).map(Message::PaneGrid),
        }
    }

    pub fn view(&self, page: Page) -> Element<'_, Message> {
        match page {
            Page::Menu => self.menu.view().map(Message::Menu).boxed(),
            Page::Tree => self.tree.view().map(Message::Tree).boxed(),
            Page::Collapsible => self.collapsible.view().map(Message::Collapsible).boxed(),
            Page::Popover => self.popover.view().map(Message::Popover).boxed(),
            Page::Layers => self.layers.view().map(Message::Layers).boxed(),
            Page::Toast => self.toast.view().map(Message::Toast).boxed(),
            Page::DatePicker => self.date_picker.view().map(Message::DatePicker).boxed(),
            Page::ColorPicker => self.color_picker.view().map(Message::ColorPicker).boxed(),
            Page::Table => self.table.view().map(Message::Table).boxed(),
            Page::Buttons => self.buttons.view().map(Message::Buttons).boxed(),
            Page::Text => text::view(),
            Page::TextInput => self.text_input.view().map(Message::TextInput).boxed(),
            Page::Toggles => self.toggles.view().map(Message::Toggles).boxed(),
            Page::Values => self.values.view().map(Message::Values).boxed(),
            Page::Pickers => self.pickers.view().map(Message::Pickers).boxed(),
            Page::Containers => self.containers.view().map(Message::Containers).boxed(),
            Page::PaneGrid => self.pane_grid.view().map(Message::PaneGrid).boxed(),
            Page::Media => media::view(),
        }
    }
}
