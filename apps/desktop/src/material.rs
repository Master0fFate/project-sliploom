use std::rc::Rc;

use zgx::canvas::{Canvas, LineCap, LineJoin, Path, Stroke};
use zgx::compose::prelude::*;
use zgx::reactive::Signal;
use zgx::scene::{Color, Rect};
use zgx::theme::Themes;
use zgx_desktop::FontData;

const FONT_FAMILY: &str = "Roboto";
const INK: Color = Color(16, 21, 28, 255);
const PAPER: Color = Color(244, 247, 252, 255);
const MUTED: Color = Color(179, 192, 209, 255);
const CONTROL: Color = Color(45, 56, 71, 255);
const ACCENT: Color = Color(255, 181, 106, 255);

pub(crate) fn roboto() -> Result<FontData, &'static str> {
    FontData::new(include_bytes!("../assets/Roboto.ttf").as_slice())
}

fn opaque_material(themes: &Themes) -> bool {
    let preferences = themes.system_preferences();
    preferences.increased_contrast || preferences.reduced_transparency
}

pub(crate) fn backdrop(acrylic: Signal<bool>, themes: Rc<Themes>) -> View {
    column()
        .w_full()
        .h_full()
        .font_family(FONT_FAMILY)
        .reactive_style(move || {
            let fill = if !opaque_material(&themes) && acrylic.get() {
                Color(16, 21, 28, 232)
            } else {
                INK
            };
            Styles::new().bg(fill)
        })
}

pub(crate) fn pane(content: View, themes: Rc<Themes>) -> View {
    column()
        .w_full()
        .p(20.)
        .gap(16.)
        .rounded(16.)
        .border(1.)
        .bg(Color(26, 34, 45, 255))
        .reactive_style(move || {
            Styles::new().border_color(if opaque_material(&themes) {
                MUTED
            } else {
                Color(49, 61, 77, 255)
            })
        })
        .child(content)
}

/// The highlighted step follows actual transfer state. No timer or decorative animation.
pub(crate) fn route(labels: [&'static str; 3], step: usize) -> View {
    let mut steps = row().w_full().gap(8.);
    for (index, label) in labels.into_iter().enumerate() {
        let color = if index <= step { ACCENT } else { CONTROL };
        steps = steps.child(
            column()
                .flex_basis(0.)
                .grow()
                .gap(8.)
                .child(div().h(4.).w_full().rounded(2.).bg(color))
                .child(
                    text(label)
                        .text_size(14.)
                        .font_weight(500)
                        .text_color(if index == step { ACCENT } else { MUTED }),
                ),
        );
    }
    steps
}

pub(crate) fn saved_progress(saved: usize, total: usize) -> View {
    let fraction = saved as f32 / total.max(1) as f32;
    canvas(move |(width, height)| {
        let mut drawing = Canvas::new();
        drawing.fill(Path::rectangle(Rect::new(0., 0., width, height)), CONTROL);
        if fraction > 0. {
            drawing.fill(
                Path::rectangle(Rect::new(0., 0., width * fraction.min(1.), height)),
                ACCENT,
            );
        }
        drawing
    })
    .w_full()
    .h(8.)
    .accessible_label(format!("{saved} of {total} files saved"))
}

pub(crate) fn wordmark() -> View {
    const MARK_WIDTH: f32 = 36.;
    const MARK_HEIGHT: f32 = 16.;
    const CAP_CENTER_OFFSET: f32 = -0.25;
    let mark = canvas(|_| {
        let top = MARK_HEIGHT * 0.26;
        let bottom = MARK_HEIGHT * 0.74;
        let start = 2.;
        let end = MARK_WIDTH - start;
        let mut path = Path::builder();
        path.move_to(start, top)
            .line_to(MARK_WIDTH * 0.42, top)
            .line_to(MARK_WIDTH * 0.62, bottom)
            .line_to(end, bottom)
            .move_to(start, bottom)
            .line_to(MARK_WIDTH * 0.36, bottom)
            .move_to(MARK_WIDTH * 0.68, top)
            .line_to(end, top);
        let mut drawing = Canvas::new();
        if let Ok(path) = path.build() {
            drawing.stroke(
                path,
                ACCENT,
                Stroke {
                    width: 1.75,
                    cap: LineCap::Round,
                    join: LineJoin::Round,
                    ..Stroke::default()
                },
            );
        }
        drawing
    })
    .size(MARK_WIDTH, MARK_HEIGHT)
    .translate(0., CAP_CENTER_OFFSET);
    row().shrink_0().gap(8.).items_center().child(mark).child(
        text(crate::APP_NAME)
            .text_size(18.)
            .font_weight(500)
            .text_color(PAPER),
    )
}

pub(crate) fn headline(label: &str) -> View {
    text(label)
        .heading(1)
        .text_size(24.)
        .font_weight(500)
        .text_color(PAPER)
        .text_wrap(true)
}

pub(crate) fn metadata(view: View) -> View {
    view.text_size(14.).text_color(MUTED).text_wrap(true)
}

pub(crate) fn primary_action(label: &str) -> View {
    action_button(text(label))
        .w_full()
        .bg(ACCENT)
        .text_color(INK)
        .hover(|s| s.bg(Color(255, 199, 144, 255)))
        .active(|s| s.bg(Color(243, 163, 87, 255)))
        .disabled_style(|s| s.bg(CONTROL).text_color(MUTED))
}

pub(crate) fn receive_primary(label: &str) -> View {
    primary_action(label).w(144.)
}

pub(crate) fn receive_actions(primary: View, choose: View) -> View {
    row().gap(8.).items_center().child(primary).child(choose)
}

pub(crate) fn quiet_action(label: View) -> View {
    action_button(label.text_size(14.))
        .h(36.)
        .px(12.)
        .bg(Color(0, 0, 0, 0))
        .text_color(MUTED)
        .hover(|s| s.bg(CONTROL))
        .active(|s| s.bg(Color(53, 53, 53, 255)))
}

fn action_button(label: View) -> View {
    button()
        .h(44.)
        .shrink_0()
        .px(16.)
        .rounded(8.)
        .border(0.)
        .items_center()
        .justify_center()
        .focus(|s| s.outline(2., PAPER).outline_offset(3.))
        .text_size(16.)
        .font_weight(500)
        .child(label)
}
