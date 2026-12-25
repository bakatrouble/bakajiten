//! Handwriting panel: drawing canvas, candidate strip, controls.

use iced::widget::canvas::{self, Canvas, Event, Path, Stroke};
use iced::widget::{column, container, mouse_area, row, text};
use iced::{Color, Element, Fill, Point, Renderer, Theme, mouse};
use iced::alignment::Horizontal;
use crate::ui::button::{self, button, Size};

use crate::app::Msg;
use crate::features::recognizer::{Grab, Msg as R, Recognizer};

/// Display-only smoothing; endpoints and the original input are preserved.
pub fn smoothed_points(stroke: &[[f32; 2]]) -> impl Iterator<Item = [f32; 2]> + '_ {
    stroke.iter().enumerate().map(|(i, &point)| {
        if i == 0 || i + 1 == stroke.len() {
            point
        } else {
            let prev = stroke[i - 1];
            let next = stroke[i + 1];
            [(prev[0] + 2.0 * point[0] + next[0]) / 4.0, (prev[1] + 2.0 * point[1] + next[1]) / 4.0]
        }
    })
}

struct Pad<'a> {
    recognizer: &'a Recognizer,
}

impl canvas::Program<Msg> for Pad<'_> {
    type State = Option<Vec<[f32; 2]>>;

    fn update(
        &self,
        state: &mut Self::State,
        event: &Event,
        bounds: iced::Rectangle,
        cursor: mouse::Cursor,
    ) -> Option<canvas::Action<Msg>> {
        let at = cursor.position_in(bounds);
        match (event, at) {
            (Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Left)), Some(p)) => {
                *state = Some(vec![[p.x, p.y]]);
                Some(canvas::Action::request_redraw().and_capture())
            }
            (Event::Mouse(mouse::Event::CursorMoved { .. }), Some(p)) => {
                state.as_mut()?.push([p.x, p.y]);
                Some(canvas::Action::request_redraw())
            }
            (Event::Mouse(mouse::Event::ButtonReleased(mouse::Button::Left)), _) => {
                let pts = state.take()?;
                Some(canvas::Action::publish(Msg::Recognizer(R::Stroke(pts, bounds.width, bounds.height))))
            }
            (Event::Mouse(mouse::Event::ButtonPressed(mouse::Button::Right)), Some(_)) => {
                *state = None;
                Some(canvas::Action::publish(Msg::Recognizer(R::Clear)).and_capture())
            }
            (Event::Mouse(mouse::Event::WheelScrolled { delta }), Some(_)) => {
                let y = match delta {
                    mouse::ScrollDelta::Lines { y, .. } | mouse::ScrollDelta::Pixels { y, .. } => *y,
                };
                let m = if y > 0.0 { R::Undo } else if y < 0.0 { R::Redo } else { return None };
                Some(canvas::Action::publish(Msg::Recognizer(m)).and_capture())
            }
            _ => None,
        }
    }

    fn draw(
        &self,
        state: &Self::State,
        renderer: &Renderer,
        theme: &Theme,
        bounds: iced::Rectangle,
        _: mouse::Cursor,
    ) -> Vec<canvas::Geometry> {
        let mut frame = canvas::Frame::new(renderer, bounds.size());
        let p = shadcn_iced_core::theme::tokens(theme).palette;
        frame.fill_rectangle(Point::ORIGIN, bounds.size(), p.muted);
        if self.recognizer.grid {
            // Uniform lattice refit on every paint: as many 40px cells
            // as fit (at least one each way), grown uniformly, centred.
            let line = Stroke::default().with_color(p.border).with_width(1.0);
            let (w, h) = (bounds.width, bounds.height);
            let cols = (w / 40.0).floor().max(1.0);
            let rows = (h / 40.0).floor().max(1.0);
            let cell = (w / cols).min(h / rows).floor().max(1.0);
            let (ox, oy) = ((w - cols * cell) / 2.0, (h - rows * cell) / 2.0);
            for i in 0..=(cols as u32) {
                let x = ox + i as f32 * cell;
                frame.stroke(&Path::line(Point::new(x, oy), Point::new(x, oy + rows * cell)), line);
            }
            for j in 0..=(rows as u32) {
                let y = oy + j as f32 * cell;
                frame.stroke(&Path::line(Point::new(ox, y), Point::new(ox + cols * cell, y)), line);
            }
        }
        let pen = Stroke::default().with_color(p.foreground).with_width(3.0).with_line_cap(canvas::LineCap::Round);
        let draw = |frame: &mut canvas::Frame, s: &[[f32; 2]], pen: Stroke| {
            let mut points = smoothed_points(s);
            let Some(first) = points.next() else { return };
            let path = Path::new(|b| {
                b.move_to(Point::new(first[0], first[1]));
                for q in points {
                    b.line_to(Point::new(q[0], q[1]));
                }
            });
            frame.stroke(&path, pen);
        };
        for s in &self.recognizer.strokes {
            draw(&mut frame, s, pen);
        }
        if let Some(s) = state {
            draw(&mut frame, s, pen.with_color(p.primary));
        }
        vec![frame.into_geometry()]
    }

    fn mouse_interaction(&self, _: &Self::State, bounds: iced::Rectangle, cursor: mouse::Cursor) -> mouse::Interaction {
        if cursor.is_over(bounds) { mouse::Interaction::Crosshair } else { mouse::Interaction::None }
    }
}

use shadcn_iced_core::icon::lucide;

const BOX: f32 = 30.0;

fn sep<'a>() -> Element<'a, Msg> {
    container(column![]).width(Fill).height(1).style(|t: &Theme| container::Style {
        background: Some(shadcn_iced_core::theme::tokens(t).palette.border.into()),
        ..Default::default()
    })
    .into()
}

/// Floating panel body (RecognizerPanel.qml layout): canvas frame and
/// a 30px toolbar column (close, grid, drag gap, undo, redo, erase),
/// separator, candidate strip, separator, status row with the
/// download button and the resize grip.
pub fn panel(r: &Recognizer, ready: bool) -> Element<'_, Msg> {
    let pad = Canvas::new(Pad { recognizer: r }).width(Fill).height(Fill);
    // Cursor keys of the search field, small, over the canvas' top-right.
    let key = |icon: shadcn_iced_core::icon::Icon, key: crate::features::recognizer::Key, tip: &'static str| -> Element<'_, Msg> {
        button::icon_button(icon).variant(button::Variant::Ghost).size(Size::IconXs).on_press(Msg::Recognizer(R::Caret(key))).tooltip(tip).into()
    };
    let keys = container(row![
        key(lucide::ARROW_LEFT, crate::features::recognizer::Key::Left, "Cursor left"),
        key(lucide::ARROW_RIGHT, crate::features::recognizer::Key::Right, "Cursor right"),
        key(lucide::DELETE, crate::features::recognizer::Key::Backspace, "Backspace"),
    ])
        .width(Fill)
        .align_x(iced::alignment::Horizontal::Right)
        .padding(4);
    let frame = container(iced::widget::stack![pad, keys]).width(Fill).height(Fill).padding(1).clip(true).style(|t: &Theme| container::Style {
        border: iced::Border { color: shadcn_iced_core::theme::tokens(t).palette.border, width: 1.0, radius: 6.0.into() },
        ..Default::default()
    });
    let toolbar = column![
        button::icon_button(lucide::X)
            .variant(button::Variant::Ghost)
            .size(Size::Sm)
            .on_press(Msg::Recognizer(R::Toggle)),
        button::icon_button(lucide::GRID)
            .active(r.grid)
            .size(Size::Sm)
            .on_press(Msg::Recognizer(R::Grid(!r.grid)))
            .tooltip("Toggle grid"),
        container(column![]).width(Fill).height(Fill),
        button::icon_button(lucide::UNDO_2)
            .variant(button::Variant::Outline)
            .disabled(r.strokes.is_empty())
            .size(Size::Sm)
            .on_press(Msg::Recognizer(R::Undo))
            .tooltip("Undo"),
        button::icon_button(lucide::REDO_2)
            .variant(button::Variant::Outline)
            .disabled(!r.can_redo())
            .size(Size::Sm)
            .on_press(Msg::Recognizer(R::Redo))
            .tooltip("Redo"),
        button::icon_button(lucide::ERASER)
            .variant(button::Variant::Outline)
            .disabled(r.strokes.is_empty() && !r.can_redo())
            .size(Size::Sm)
            .on_press(Msg::Recognizer(R::Redo))
            .tooltip("Clear"),
    ]
        .width(BOX)
        .spacing(4)
        .height(Fill);
    let strip = crate::widgets::strip::strip(&r.candidates, |c| Msg::Recognizer(R::Pick(c.to_string())))
        .empty(column![
            text("Draw a Japanese character here and select a candidate").size(12),
            text("Right-click removes drawing, scroll for undo/redo").size(12),
        ].align_x(Horizontal::Center));
    let mut status = row![text(r.status.as_str()).size(12).width(Fill)].spacing(8).align_y(iced::Center);
    if !ready {
        status = status.push(button("Download…").variant(button::Variant::Outline).on_press(Msg::OpenDictionaries));
    }
    let body = column![row![frame, toolbar].height(Fill).spacing(8), sep(), strip, sep(), status].spacing(8).padding(8);
    let panel = container(body)
        .width(r.size.0)
        .height(r.size.1)
        .style(|t: &Theme| {
            let p = shadcn_iced_core::theme::tokens(t).palette;
            container::Style {
                background: Some(p.background.into()),
                border: iced::Border { color: p.border, width: 1.0, radius: 8.0.into() },
                shadow: iced::Shadow { color: Color::from_rgba(0.0, 0.0, 0.0, 0.55), offset: iced::Vector::new(2.0, 3.0), blur_radius: 12.0 },
                ..Default::default()
            }
        })
        ;
    let lit = r.hot || r.dragging();
    let corner = mouse_area(Canvas::new(Corner { lit }).width(CORNER).height(CORNER))
        .on_press(Msg::Recognizer(R::Press(Grab::Resize)))
        .on_enter(Msg::Recognizer(R::Hot(true)))
        .on_exit(Msg::Recognizer(R::Hot(false)))
        .interaction(iced::mouse::Interaction::ResizingDiagonallyDown);
    iced::widget::stack![panel, container(corner).width(r.size.0).height(r.size.1).align_right(r.size.0).align_bottom(r.size.1)].into()
}

const CORNER: f32 = 28.0;

/// The panel's bottom-right rounded corner, always drawn in the accent
/// color: half strength at rest, full while the grip is hot.
struct Corner {
    lit: bool,
}

impl canvas::Program<Msg> for Corner {
    type State = ();

    fn draw(&self, _: &(), renderer: &Renderer, theme: &Theme, bounds: iced::Rectangle, _: mouse::Cursor) -> Vec<canvas::Geometry> {
        let mut frame = canvas::Frame::new(renderer, bounds.size());
        {
            let (far, r) = (CORNER - 0.5, 8.0);
            let c = Point::new(far - r, far - r);
            let path = Path::new(|b| {
                b.move_to(Point::new(c.x - 12.0, far));
                b.line_to(Point::new(c.x, far));
                b.arc(canvas::path::Arc { center: c, radius: r, start_angle: iced::Radians(std::f32::consts::FRAC_PI_2), end_angle: iced::Radians(0.0) });
                b.line_to(Point::new(far, c.y - 12.0));
            });
            let mut accent = shadcn_iced_core::theme::tokens(theme).palette.primary;
            if !self.lit {
                accent.a *= 0.5;
            }
            frame.stroke(&path, Stroke::default().with_color(accent).with_width(3.0).with_line_cap(canvas::LineCap::Round));
        }
        vec![frame.into_geometry()]
    }
}
