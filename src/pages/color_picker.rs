//! `widgets::color_picker_two` — the colour overlay.
//!
//! Like the date picker, the widget draws nothing in place: it is an overlay
//! anchor that has to stay in the tree every frame.

use iced::Widget;
use iced::widget::{button, column, container, row, text};
use iced::{Color, Element, Task};

use widgets::color_picker_two::{ColorModel, PickerPage, SwatchGroup, color_picker_two};

use crate::ui::{section, with_readout};

#[derive(Debug, Clone)]
pub enum Message {
    Open,
    Close,
    Changed(Color),
    ModelChosen(ColorModel),
    PageChosen(PickerPage),
}

#[derive(Debug)]
pub struct State {
    open: bool,
    color: Color,
    model: ColorModel,
    page: PickerPage,
}

impl Default for State {
    fn default() -> Self {
        Self {
            open: false,
            color: Color::from_rgb8(0x67, 0x50, 0xA4),
            model: ColorModel::Hsl,
            page: PickerPage::Picker,
        }
    }
}

impl State {
    pub fn update(&mut self, message: Message) -> Task<Message> {
        match message {
            Message::Open => self.open = true,
            Message::Close => self.open = false,
            Message::Changed(color) => self.color = color,
            Message::ModelChosen(model) => self.model = model,
            Message::PageChosen(page) => self.page = page,
        }

        Task::none()
    }

    pub fn view(&self) -> Element<'_, Message> {
        let swatch = container(iced::widget::space())
            .width(72)
            .height(32)
            .style(move |_theme: &iced::Theme| container::Style {
                background: Some(self.color.into()),
                border: iced::Border {
                    radius: 6.0.into(),
                    ..iced::Border::default()
                },
                ..container::Style::default()
            });

        let picker = section(
            "Picker",
            "A saturation/value field with the model's sliders underneath, plus \
             hex entry and an eyedropper where the platform supports one.",
            column![
                with_readout(
                    button(text("Open the picker").size(14)).on_press(Message::Open),
                    hex(self.color),
                ),
                swatch,
            ]
            .spacing(12),
        );

        let models = section(
            "Slider model",
            "The same colour, expressed three ways. Switching model changes the \
             sliders, never the colour.",
            row(ColorModel::ALL.iter().map(|model| {
                chip(model_label(*model), self.model == *model, Message::ModelChosen(*model))
            }))
            .spacing(8),
        );

        let pages = section(
            "Page",
            "`Contrast` swaps the sliders for a WCAG readout against a chosen \
             background.",
            row([
                chip("Picker", self.page == PickerPage::Picker, Message::PageChosen(PickerPage::Picker)),
                chip(
                    "Contrast",
                    self.page == PickerPage::Contrast,
                    Message::PageChosen(PickerPage::Contrast),
                ),
            ])
            .spacing(8),
        );

        // The invisible anchor.
        let anchor: Element<'_, Message> = color_picker_two(self.open, self.color)
            .model(self.model)
            .page(self.page)
            .swatches(swatches())
            .on_change(Message::Changed)
            .on_close(|| Message::Close)
            .boxed();

        column![picker, models, pages, anchor].spacing(16).boxed()
    }
}

fn chip(label: &'static str, selected: bool, message: Message) -> Element<'static, Message> {
    button(text(label).size(13))
        .padding([5, 12])
        .style(move |theme, status| {
            if selected {
                button::primary(theme, status)
            } else {
                button::secondary(theme, status)
            }
        })
        .on_press(message)
        .boxed()
}

fn model_label(model: ColorModel) -> &'static str {
    match model {
        ColorModel::Hsl => "HSL",
        ColorModel::Hsv => "HSV",
        ColorModel::Rgb => "RGB",
    }
}

fn hex(color: Color) -> String {
    let channel = |value: f32| (value.clamp(0.0, 1.0) * 255.0).round() as u8;

    format!(
        "#{:02X}{:02X}{:02X}",
        channel(color.r),
        channel(color.g),
        channel(color.b)
    )
}

/// A couple of named groups, so the picker's swatch strip has something in it.
fn swatches() -> Vec<SwatchGroup> {
    vec![
        SwatchGroup::new(
            "Material",
            vec![
                Color::from_rgb8(0x67, 0x50, 0xA4),
                Color::from_rgb8(0x0B, 0x57, 0xD0),
                Color::from_rgb8(0x00, 0x69, 0x6E),
                Color::from_rgb8(0x2E, 0x7D, 0x32),
                Color::from_rgb8(0x8A, 0x51, 0x00),
                Color::from_rgb8(0xB3, 0x26, 0x1E),
            ],
        ),
        SwatchGroup::new(
            "Neutrals",
            vec![
                Color::from_rgb8(0x11, 0x11, 0x11),
                Color::from_rgb8(0x44, 0x44, 0x44),
                Color::from_rgb8(0x88, 0x88, 0x88),
                Color::from_rgb8(0xCC, 0xCC, 0xCC),
                Color::WHITE,
            ],
        ),
    ]
}
