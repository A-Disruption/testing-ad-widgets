//! A showcase for four local crates, in the shape GPUI-Component uses: a
//! sidebar of pages, one page per widget family, and a theme switcher that
//! repaints all of them at once.
//!
//! - `iced-native-frame` draws the window decorations, so the title bar is
//!   ordinary iced content that still drags, resizes, and snaps natively.
//! - `widgets` supplies the custom widgets, starting with the menu bar living
//!   in that title bar.
//! - `advanced-table` supplies the data grid.
//! - `material_theme` supplies the palette, and this crate's `m3` module
//!   bridges it to the widgets that ship no Material style of their own.

mod m3;
mod pages;
mod ui;

use iced::Widget;
use iced::widget::{button, column, container, row, scrollable, space, svg, text};
use iced::{Alignment, Element, Fill, Subscription, Task, Theme, window};

use iced_native_frame::{DecorationMode, FrameAction, NativeFrame, NativeFrameConfig};

use material_theme::{MaterialTheme, Mode, Variant, scheme_for};

use widgets::anchor::{Align, Side};
use widgets::lucide::{self, Icon};
use widgets::menu::{Item, Menu, item, menu, menu_bar, separator, submenu, toggle};

use pages::Page;

/// The seeds offered under `Accent`. A single ARGB color is all M3 needs; every
/// other role is solved from it.
const SEEDS: &[(&str, u32)] = &[
    ("Purple", 0xFF6750A4),
    ("Blue", 0xFF0B57D0),
    ("Teal", 0xFF00696E),
    ("Green", 0xFF2E7D32),
    ("Amber", 0xFF8A5100),
    ("Crimson", 0xFFB3261E),
];

/// The M3 harmonization strategies, which change how far the other roles are
/// allowed to drift from the seed.
const VARIANTS: &[(&str, Variant)] = &[
    ("Tonal Spot", Variant::TonalSpot),
    ("Vibrant", Variant::Vibrant),
    ("Expressive", Variant::Expressive),
    ("Fidelity", Variant::Fidelity),
    ("Content", Variant::Content),
    ("Neutral", Variant::Neutral),
    ("Monochrome", Variant::Monochrome),
    ("Rainbow", Variant::Rainbow),
    ("Fruit Salad", Variant::FruitSalad),
];

/// The size the title-bar menu triggers render at, so they clear the 32 logical
/// pixels the frame gives the caption on Windows.
const TITLE_TEXT_SIZE: f32 = 13.0;

const SIDEBAR_WIDTH: f32 = 220.0;

fn main() -> iced::Result {
    // `--decorations system` (or ICED_NATIVE_FRAME_DECORATIONS=system) hands the
    // title bar back to the OS, which is the quickest way to tell a frame bug
    // apart from a widget bug when testing on a new platform.
    let frame = NativeFrame::new(
        NativeFrameConfig::platform_default().decoration_mode(decoration_mode()),
    );

    // One helper instead of per-platform `decorations` / `transparent` /
    // `platform_specific` branches: it sets DWM rounding on Windows, Linux
    // transparency only when the client-side shadow is on, and the
    // traffic-light-friendly settings on macOS.
    let settings = frame.window_settings(window::Settings {
        size: iced::Size::new(1280.0, 800.0),
        min_size: Some(iced::Size::new(720.0, 480.0)),

        ..window::Settings::default()
    });

    iced::application(move || App::new(frame.clone()), App::update, App::view)
        .title("iced widget showcase")
        .window(settings)
        .theme(App::theme)
        .subscription(App::subscription)
        // Several widgets draw their glyphs — the menu's checkmark and chevron,
        // the cog in the title bar — from Lucide, so it has to be registered
        // once at startup.
        .fonts([widgets::lucide::FONT_BYTES])
        .run()
}

fn decoration_mode() -> DecorationMode {
    let mut args = std::env::args().skip(1);
    let mut raw = std::env::var("ICED_NATIVE_FRAME_DECORATIONS").ok();

    while let Some(arg) = args.next() {
        if arg == "--decorations" {
            raw = args.next();
        } else if let Some(value) = arg.strip_prefix("--decorations=") {
            raw = Some(value.to_owned());
        }
    }

    match raw.as_deref() {
        Some("system") => DecorationMode::System,
        _ => DecorationMode::Custom,
    }
}

/// Which theme the app is currently painted with.
#[derive(Debug, Clone, PartialEq)]
enum Selection {
    /// The Material scheme built from [`Material`].
    Material,
    /// One of `iced::Theme::ALL`.
    BuiltIn(Theme),
}

/// The three inputs `MaterialTheme` solves a whole scheme from.
#[derive(Debug, Clone, Copy)]
struct Material {
    seed: usize,
    mode: Mode,
    variant: Variant,
}

#[derive(Debug)]
struct App {
    frame: NativeFrame,
    window_id: Option<window::Id>,

    selection: Selection,
    material: Material,

    page: Page,
    pages: pages::State,
}

#[derive(Debug, Clone)]
enum Message {
    WindowFound(Option<window::Id>),
    FrameInstalled(Result<(), String>),
    Frame(FrameAction),

    Navigate(Page),

    UseMaterial,
    SeedChosen(usize),
    ModeChosen(Mode),
    VariantChosen(Variant),
    BuiltInChosen(Theme),

    Page(pages::Message),
}

impl App {
    fn new(frame: NativeFrame) -> (Self, Task<Message>) {
        (
            Self {
                frame,
                window_id: None,

                selection: Selection::Material,
                material: Material {
                    seed: 0,
                    mode: Mode::Dark,
                    variant: Variant::TonalSpot,
                },

                page: Page::Menu,
                pages: pages::State::default(),
            },
            window::latest().map(Message::WindowFound),
        )
    }

    fn update(&mut self, message: Message) -> Task<Message> {
        match message {
            Message::WindowFound(Some(window_id)) => {
                self.window_id = Some(window_id);

                self.frame.install(window_id).map(Message::FrameInstalled)
            }

            Message::WindowFound(None) => Task::none(),

            Message::FrameInstalled(Ok(())) => Task::none(),

            Message::FrameInstalled(Err(error)) => {
                eprintln!("Native frame installation failed: {error}");

                Task::none()
            }

            // `update` now takes the same constructor `view` gets, so the frame
            // can chain follow-up state queries — re-reading the real maximized
            // state after a toggle — back into this loop.
            Message::Frame(action) => self.frame.update(action, Message::Frame),

            Message::Navigate(page) => {
                self.page = page;

                Task::none()
            }

            Message::UseMaterial => {
                self.selection = Selection::Material;

                Task::none()
            }

            // Touching any Material knob also selects Material, so the rows act
            // like one control instead of needing a separate "use it" step.
            Message::SeedChosen(index) => {
                self.material.seed = index;
                self.selection = Selection::Material;

                Task::none()
            }

            Message::ModeChosen(mode) => {
                self.material.mode = mode;
                self.selection = Selection::Material;

                Task::none()
            }

            Message::VariantChosen(variant) => {
                self.material.variant = variant;
                self.selection = Selection::Material;

                Task::none()
            }

            Message::BuiltInChosen(theme) => {
                self.selection = Selection::BuiltIn(theme);

                Task::none()
            }

            Message::Page(message) => self.pages.update(message).map(Message::Page),
        }
    }

    /// Off Windows the frame needs window events to mirror focus and
    /// maximization; on Windows the subclass reports those itself and this
    /// narrows to close events, which release the frame's per-window state.
    fn subscription(&self) -> Subscription<Message> {
        self.frame.subscription().map(Message::Frame)
    }

    fn theme(&self) -> Theme {
        match &self.selection {
            Selection::Material => MaterialTheme::with_variant(
                SEEDS[self.material.seed].1,
                self.material.mode,
                self.material.variant,
            )
            .into(),

            Selection::BuiltIn(theme) => theme.clone(),
        }
    }

    fn view(&self) -> Element<'_, Message> {
        let body = self.body();

        // Before the window resolves there is no frame to hang the title bar
        // on, so the body stands alone for that first frame.
        let Some(window_id) = self.window_id else {
            return body;
        };

        // With system decorations the OS owns the caption, so there is nowhere
        // to put the menus; they become an ordinary toolbar above the body
        // instead of vanishing with the custom frame.
        if !self.frame.decoration_mode().uses_custom_frame() {
            return column![
                container(self.title_bar())
                    .padding([4, 8])
                    .width(Fill)
                    .style(|theme: &Theme| container::Style {
                        background: Some(scheme_for(theme).surface_container_low.into()),
                        ..container::Style::default()
                    }),
                body,
            ]
            .boxed();
        }

        let icon: Element<'_, Message> = svg(svg::Handle::from_path(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/assets/app-icon.svg"
        )))
        .width(Fill)
        .height(Fill)
        .style(|theme: &Theme, _status| svg::Style {
            color: Some(scheme_for(theme).primary),
        })
        .boxed();

        self.frame.view(
            window_id,
            "iced widget showcase",
            Some(icon),
            Some(self.title_bar()),
            body,
            Message::Frame,
        )
    }

    fn body(&self) -> Element<'_, Message> {
        row![self.sidebar(), self.content()].boxed()
    }

    /// The page list, grouped by the crate each widget comes from.
    fn sidebar(&self) -> Element<'_, Message> {
        let mut items = column![].spacing(2).padding(12);

        for (heading, section) in Page::SECTIONS {
            items = items.push(
                container(text(*heading).size(11))
                    .padding([12, 10])
                    .style(|theme: &Theme| container::Style {
                        text_color: Some(scheme_for(theme).on_surface_variant),
                        ..container::Style::default()
                    })
                    .boxed(),
            );

            for page in *section {
                let is_current = self.page == *page;

                items = items.push(
                    button(text(page.title()).size(14))
                        .width(Fill)
                        .padding([7, 10])
                        .style(move |theme: &Theme, status| nav_style(theme, status, is_current))
                        .on_press(Message::Navigate(*page))
                        .boxed(),
                );
            }
        }

        container(scrollable(items).height(Fill))
            .width(SIDEBAR_WIDTH)
            .height(Fill)
            .style(|theme: &Theme| container::Style {
                background: Some(scheme_for(theme).surface_container_low.into()),
                ..container::Style::default()
            })
            .boxed()
    }

    /// The heading, blurb, and the current page's own content.
    fn content(&self) -> Element<'_, Message> {
        let heading = column![
            text(self.page.title()).size(28),
            text(self.page.blurb())
                .size(14)
                .style(|theme: &Theme| text::Style {
                    color: Some(scheme_for(theme).on_surface_variant),
                    selection: None,
                }),
        ]
        .spacing(4);

        // Scrolling lives here rather than in each page, so a page can be
        // written as a plain column and still work at any window height.
        scrollable(
            column![heading, self.pages.view(self.page).map(Message::Page)]
                .spacing(20)
                .padding(24)
                .width(Fill),
        )
        .height(Fill)
        .boxed()
    }

    /// The application-owned strip between the window title and the caption
    /// buttons.
    ///
    /// The frame wraps this in a `mouse_area` that starts a window drag only
    /// when no child claimed the press — which is exactly what makes the menus
    /// below work here: a menu claims the press on its own trigger, while the
    /// gaps around them still drag the window.
    fn title_bar(&self) -> Element<'_, Message> {
        row![
            menu_bar(vec![self.file_menu(), self.view_menu()]).spacing(2.0),
            space().width(Fill),
            self.theme_menu(),
        ]
        .spacing(4)
        .align_y(Alignment::Center)
        .boxed()
    }

    /// The cog at the right of the title bar.
    ///
    /// `Align::End` pins the panel's trailing edge to the trigger's, so it
    /// opens inward instead of off the right edge of the window.
    fn theme_menu(&self) -> Element<'_, Message> {
        let cog = lucide::icon(Icon::Settings).size(TITLE_TEXT_SIZE + 2.0);

        let items = vec![
            toggle(
                text("Material 3"),
                matches!(self.selection, Selection::Material),
            )
            .on_press(Message::UseMaterial),
            submenu(text("Accent"), self.seed_items()),
            submenu(text("Variant"), self.variant_items()),
            submenu(text("Mode"), self.mode_items()),
            separator(),
            // Twenty-two built-ins in one flat panel would run off the bottom
            // of the window, so they are split the way they actually differ.
            submenu(text("Light Themes"), self.built_in_items(false)),
            submenu(text("Dark Themes"), self.built_in_items(true)),
        ];

        menu(cog, items)
            .trigger_padding([4, 8])
            .side(Side::Bottom)
            .align(Align::End)
            .min_width(180.0)
            .style(m3::menu::material)
            .boxed()
    }

    fn seed_items(&self) -> Vec<Item<'_, Message>> {
        SEEDS
            .iter()
            .enumerate()
            .map(|(index, (label, _))| {
                let is_current =
                    self.selection == Selection::Material && self.material.seed == index;

                toggle(text(*label), is_current).on_press(Message::SeedChosen(index))
            })
            .collect()
    }

    fn variant_items(&self) -> Vec<Item<'_, Message>> {
        VARIANTS
            .iter()
            .map(|(label, variant)| {
                let is_current =
                    self.selection == Selection::Material && self.material.variant == *variant;

                toggle(text(*label), is_current).on_press(Message::VariantChosen(*variant))
            })
            .collect()
    }

    fn mode_items(&self) -> Vec<Item<'_, Message>> {
        [("Light", Mode::Light), ("Dark", Mode::Dark)]
            .into_iter()
            .map(|(label, mode)| {
                let is_current =
                    self.selection == Selection::Material && self.material.mode == mode;

                toggle(text(label), is_current).on_press(Message::ModeChosen(mode))
            })
            .collect()
    }

    fn built_in_items(&self, dark: bool) -> Vec<Item<'_, Message>> {
        Theme::ALL
            .iter()
            .filter(|theme| theme.palette().is_dark == dark)
            .map(|theme| {
                let is_current = self.selection == Selection::BuiltIn(theme.clone());

                toggle(text(theme.to_string()), is_current)
                    .on_press(Message::BuiltInChosen(theme.clone()))
            })
            .collect()
    }

    /// A navigation menu, which doubles as the menu widget's own proof that it
    /// works inside a caption region.
    fn file_menu(&self) -> Menu<'_, Message> {
        menu(
            title_label("File"),
            vec![
                submenu(
                    text("Custom Widgets"),
                    Page::SECTIONS[0]
                        .1
                        .iter()
                        .map(|page| navigate_item(*page, self.page))
                        .collect(),
                ),
                submenu(
                    text("Built-in Widgets"),
                    Page::SECTIONS[1]
                        .1
                        .iter()
                        .map(|page| navigate_item(*page, self.page))
                        .collect(),
                ),
            ],
        )
        .trigger_padding([4, 8])
        .style(m3::menu::material)
    }

    fn view_menu(&self) -> Menu<'_, Message> {
        menu(
            title_label("View"),
            vec![
                item(row![text("Next page"), space().width(Fill), text("↓").size(12)].spacing(24))
                    .on_press(Message::Navigate(self.neighbour(1))),
                item(
                    row![text("Previous page"), space().width(Fill), text("↑").size(12)]
                        .spacing(24),
                )
                .on_press(Message::Navigate(self.neighbour(-1))),
            ],
        )
        .trigger_padding([4, 8])
        .style(m3::menu::material)
    }

    /// The page `offset` places away in the flattened sidebar order, wrapping
    /// at both ends.
    fn neighbour(&self, offset: isize) -> Page {
        let all: Vec<Page> = Page::SECTIONS
            .iter()
            .flat_map(|(_, section)| section.iter().copied())
            .collect();

        let current = all.iter().position(|page| *page == self.page).unwrap_or(0);
        let next = (current as isize + offset).rem_euclid(all.len() as isize) as usize;

        all[next]
    }
}

fn navigate_item<'a>(page: Page, current: Page) -> Item<'a, Message> {
    toggle(text(page.title()), page == current).on_press(Message::Navigate(page))
}

/// A menu-bar trigger label, sized to sit inside the caption.
fn title_label(label: &str) -> iced::widget::Text<'_> {
    text(label).size(TITLE_TEXT_SIZE)
}

/// A sidebar entry. The selected one is a filled tonal surface; the rest are
/// flat until pointed at.
fn nav_style(theme: &Theme, status: button::Status, is_current: bool) -> button::Style {
    use material_theme::tokens::{shape, state};

    let s = scheme_for(theme);

    let hovered = matches!(status, button::Status::Hovered | button::Status::Pressed);

    let background = match (is_current, hovered) {
        (true, _) => Some(s.secondary_container.into()),
        (false, true) => Some(
            material_theme::mix_alpha(s.surface_container_low, s.on_surface, state::HOVER).into(),
        ),
        (false, false) => None,
    };

    button::Style {
        background,
        text_color: if is_current {
            s.on_secondary_container
        } else {
            s.on_surface_variant
        },
        border: iced::Border {
            radius: shape::FULL.into(),
            ..iced::Border::default()
        },
        shadow: iced::Shadow::default(),
        snap: false,
    }
}
