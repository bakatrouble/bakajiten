//! Stroke-order diagram and player (KanjiStrokeView parity): completed
//! strokes full, the next one drawn fractionally by arc length at a
//! constant pen speed, numbered badges for completed strokes only.

use std::time::Instant;

use iced::widget::canvas::{self, Path, Stroke, Text};
use iced::widget::{row, text};
use iced::{Color, Element, Fill, Point, Rectangle, Renderer, Size, Theme, mouse};
use shadcn_iced_core::icon::lucide;
use crate::app::Msg as App;
use crate::ui::button;
use crate::ui::slider::slider;

/// Pen travel per second in KanjiVG units (256 box) at speed 1.
const UNITS_PER_SPEED: f32 = 40.0;

#[derive(Clone, Debug)]
pub enum PlayerMsg {
    Play,
    Pause,
    Stop,
    Restart,
    Prev,
    Next,
    Speed(u32),
    Tick(Instant),
}

/// Playback state: `pos` is strokes completed plus the fraction of the
/// next one; `pos == count` shows the whole character.
pub struct Player {
    pub pos: f32,
    pub playing: bool,
    pub speed: u32,
    count: usize,
    last: Option<Instant>,
}

impl Player {
    pub fn new(count: usize) -> Self {
        Self { pos: count as f32, playing: false, speed: 5, count, last: None }
    }

    pub fn update(&mut self, m: PlayerMsg, strokes: &[Vec<(f32, f32)>]) {
        let n = self.count as f32;
        match m {
            PlayerMsg::Play => {
                if self.pos >= n {
                    self.pos = 0.0;
                }
                self.playing = true;
                self.last = None;
            }
            PlayerMsg::Pause => self.playing = false,
            PlayerMsg::Stop => {
                self.playing = false;
                self.pos = n;
            }
            PlayerMsg::Restart => {
                self.pos = 0.0;
                self.playing = true;
                self.last = None;
            }
            PlayerMsg::Prev => {
                self.playing = false;
                self.pos = (self.pos.floor() - if self.pos.fract() == 0.0 { 1.0 } else { 0.0 }).max(0.0);
            }
            PlayerMsg::Next => {
                self.playing = false;
                self.pos = (self.pos.floor() + 1.0).min(n);
            }
            PlayerMsg::Speed(v) => self.speed = v.clamp(1, 10),
            PlayerMsg::Tick(now) => {
                let dt = self.last.map_or(0.016, |l| now.saturating_duration_since(l).as_secs_f32()).min(0.1);
                self.last = Some(now);
                let mut dist = self.speed as f32 * UNITS_PER_SPEED * dt;
                while dist > 0.0 && self.pos < n {
                    let cur = self.pos.floor() as usize;
                    let len = polyline_len(&strokes[cur]).max(1.0);
                    let left = (1.0 - self.pos.fract()) * len;
                    if dist >= left {
                        dist -= left;
                        self.pos = cur as f32 + 1.0;
                    } else {
                        self.pos += dist / len;
                        dist = 0.0;
                    }
                }
                if self.pos >= n {
                    self.pos = n;
                    self.playing = false;
                }
            }
        }
    }
}

fn polyline_len(s: &[(f32, f32)]) -> f32 {
    s.windows(2).map(|w| ((w[1].0 - w[0].0).powi(2) + (w[1].1 - w[0].1).powi(2)).sqrt()).sum()
}

/// Points of `s` covering `fraction` of its arc length.
fn arc_slice(s: &[(f32, f32)], fraction: f32) -> Vec<(f32, f32)> {
    let total = polyline_len(s);
    let mut left = total * fraction;
    let mut out = vec![s[0]];
    for w in s.windows(2) {
        let seg = ((w[1].0 - w[0].0).powi(2) + (w[1].1 - w[0].1).powi(2)).sqrt();
        if seg >= left {
            let t = if seg > 0.0 { left / seg } else { 0.0 };
            out.push((w[0].0 + (w[1].0 - w[0].0) * t, w[0].1 + (w[1].1 - w[0].1) * t));
            return out;
        }
        left -= seg;
        out.push(w[1]);
    }
    out
}

pub struct Diagram<'a> {
    pub strokes: &'a [Vec<(f32, f32)>],
    pub pos: f32,
}

/// Ink colour of stroke `i` of `n` (the ramp of the earlier player).
fn ramp(t: f32) -> Color {
    Color { r: 0.35 + 0.65 * t, g: 0.8 - 0.4 * t, b: 1.0 - 0.8 * t, a: 1.0 }
}

/// Badge fill of stroke `i` of `n`: hue 0.62 (blue) to 0.33 (green).
fn badge_color(i: usize, n: usize) -> Color {
    let t = if n > 1 { i as f32 / (n - 1) as f32 } else { 0.0 };
    let (h, s, l) = ((0.62 + (0.33 - 0.62) * t) * 360.0, 0.70_f32, 0.42_f32);
    let c = (1.0 - (2.0 * l - 1.0).abs()) * s;
    let x = c * (1.0 - ((h / 60.0) % 2.0 - 1.0).abs());
    let m = l - c / 2.0;
    let (r, g, b) = match (h / 60.0) as u32 {
        0 => (c, x, 0.0),
        1 => (x, c, 0.0),
        2 => (0.0, c, x),
        3 => (0.0, x, c),
        4 => (x, 0.0, c),
        _ => (c, 0.0, x),
    };
    Color { r: r + m, g: g + m, b: b + m, a: 1.0 }
}

/// The ink fitted by its bounds into a square with room for the badges.
struct Fit {
    ox: f32,
    oy: f32,
    cell: f32,
    scale: f32,
    bx0: f32,
    by0: f32,
    shift_x: f32,
    shift_y: f32,
}

impl Fit {
    fn new(strokes: &[Vec<(f32, f32)>], size: Size, badge: f32) -> Self {
        let pts = strokes.iter().flatten();
        let (mut x0, mut y0, mut x1, mut y1) = (f32::MAX, f32::MAX, f32::MIN, f32::MIN);
        for &(x, y) in pts {
            (x0, y0, x1, y1) = (x0.min(x), y0.min(y), x1.max(x), y1.max(y));
        }
        let (bx, by) = if x0 <= x1 { (x1 - x0, y1 - y0) } else { (0.0, 0.0) };
        let span = bx.max(by);
        let cell = (size.width.min(size.height) - 2.0 * badge * 1.1).max(1.0);
        let scale = if span > 0.0 { cell / span } else { 1.0 };
        // The narrower ink dimension is centred in the square.
        Self {
            ox: (size.width - cell) / 2.0,
            oy: (size.height - cell) / 2.0,
            cell,
            scale,
            bx0: if x0 <= x1 { x0 } else { 0.0 },
            by0: if y0 <= y1 { y0 } else { 0.0 },
            shift_x: (cell - bx * scale) / 2.0,
            shift_y: (cell - by * scale) / 2.0,
        }
    }

    fn map(&self, (x, y): (f32, f32)) -> Point {
        Point::new(self.ox + self.shift_x + (x - self.bx0) * self.scale, self.oy + self.shift_y + (y - self.by0) * self.scale)
    }
}

/// Where the badge of a stroke goes: next to its start, clear of the
/// badges `placed` before (first free of the preferred direction, then the
/// compass points, near and far).
const R: f32 = std::f32::consts::FRAC_1_SQRT_2;

fn place(start: Point, end: Point, size: Size, badge: f32, placed: &[Rectangle]) -> Rectangle {
    let (dx, dy) = (end.x - start.x, end.y - start.y);
    let dir = if dx.abs() + dy.abs() < 1.0 || dx.abs() >= dy.abs() { (R, -R) } else { (-1.0, 0.0) };
    const COMPASS: [(f32, f32); 8] = [(1.0, 0.0), (R, R), (0.0, 1.0), (-R, R), (-1.0, 0.0), (-R, -R), (0.0, -1.0), (R, -R)];
    let rect = |(ux, uy): (f32, f32), dist: f32| {
        let cx = (start.x + ux * dist * badge).clamp(badge / 2.0, size.width - badge / 2.0);
        let cy = (start.y + uy * dist * badge).clamp(badge / 2.0, size.height - badge / 2.0);
        Rectangle::new(Point::new(cx - badge / 2.0, cy - badge / 2.0), Size::new(badge, badge))
    };
    let gap = badge * 0.1;
    for dist in [1.0, 1.9] {
        for d in std::iter::once(dir).chain(COMPASS) {
            let r = rect(d, dist);
            let clash = placed.iter().any(|p| r.x < p.x + badge + gap && r.x + badge + gap > p.x && r.y < p.y + badge + gap && r.y + badge + gap > p.y);
            if !clash {
                return r;
            }
        }
    }
    rect(dir, 1.0)
}

impl<Message> canvas::Program<Message> for Diagram<'_> {
    type State = ();

    fn draw(&self, _: &(), renderer: &Renderer, theme: &Theme, bounds: Rectangle, _: mouse::Cursor) -> Vec<canvas::Geometry> {
        let mut frame = canvas::Frame::new(renderer, bounds.size());
        let p = shadcn_iced_core::theme::tokens(theme).palette;
        let radius = shadcn_iced_core::tokens(theme).radius_lg();
        frame.fill(&Path::rounded_rectangle(Point::ORIGIN, bounds.size(), radius.into()), p.muted);
        if self.strokes.is_empty() {
            return vec![frame.into_geometry()];
        }
        let min_dim = bounds.width.min(bounds.height);
        let badge = (min_dim * 0.075).max(12.0);
        let fit = Fit::new(self.strokes, bounds.size(), badge);
        // The grid over the fitted square: its border and the quarter lines.
        let line = Stroke::default().with_color(p.border).with_width(1.0);
        frame.stroke(&Path::rectangle(Point::new(fit.ox, fit.oy), Size::new(fit.cell, fit.cell)), line);
        let quarters = Path::new(|b| {
            for i in 1..4 {
                let t = fit.cell * i as f32 / 4.0;
                b.move_to(Point::new(fit.ox + t, fit.oy));
                b.line_to(Point::new(fit.ox + t, fit.oy + fit.cell));
                b.move_to(Point::new(fit.ox, fit.oy + t));
                b.line_to(Point::new(fit.ox + fit.cell, fit.oy + t));
            }
        });
        frame.stroke(&quarters, line);
        // The strokes: the done ones in full, the next by its arc length.
        let width = (min_dim * 0.04).max(3.5);
        let ink = |color: Color| Stroke::default().with_color(color).with_width(width).with_line_cap(canvas::LineCap::Round).with_line_join(canvas::LineJoin::Round);
        let n = self.strokes.len().max(1) as f32;
        let done = (self.pos.floor() as usize).min(self.strokes.len());
        let polyline = |frame: &mut canvas::Frame, pts: &[(f32, f32)], color: Color| match pts {
            [] => {}
            [one] => frame.fill(&Path::circle(fit.map(*one), width / 2.0), color),
            [first, rest @ ..] => {
                let path = Path::new(|b| {
                    b.move_to(fit.map(*first));
                    for &pt in rest {
                        b.line_to(fit.map(pt));
                    }
                });
                frame.stroke(&path, ink(color));
            }
        };
        for (i, s) in self.strokes[..done].iter().enumerate() {
            polyline(&mut frame, s, ramp(i as f32 / n));
        }
        if done < self.strokes.len() && self.pos.fract() > 0.0 {
            polyline(&mut frame, &arc_slice(&self.strokes[done], self.pos.fract()), ramp(done as f32 / n));
        }
        // Numbered badges of the done strokes, with a pointer to the start.
        let mut placed: Vec<Rectangle> = Vec::new();
        for (i, s) in self.strokes.iter().enumerate().take(done) {
            let (Some(&first), Some(&last)) = (s.first(), s.last()) else { continue };
            let (start, end) = (fit.map(first), fit.map(last));
            let rect = place(start, end, bounds.size(), badge, &placed);
            placed.push(rect);
            let fill = badge_color(i, self.strokes.len());
            let centre = rect.center();
            frame.fill(&Path::rounded_rectangle(rect.position(), rect.size(), (badge / 3.0).into()), fill);
            let (dx, dy) = (centre.x - start.x, centre.y - start.y);
            let dist = dx.hypot(dy).max(1.0);
            let (ax, ay) = (dx / dist, dy / dist);
            let base = Point::new(start.x + ax * badge * 0.55, start.y + ay * badge * 0.55);
            let half = badge * 0.24;
            let pointer = Path::new(|b| {
                b.move_to(start);
                b.line_to(Point::new(base.x - ay * half, base.y + ax * half));
                b.line_to(Point::new(base.x + ay * half, base.y - ax * half));
                b.close();
            });
            frame.fill(&pointer, fill);
            frame.fill_text(Text {
                content: (i + 1).to_string(),
                position: Point::new(centre.x, centre.y + 1.0),
                color: Color::WHITE,
                size: (badge * 0.55).max(7.0).into(),
                font: shadcn_iced_core::font::bold(),
                align_x: iced::alignment::Horizontal::Center.into(),
                align_y: iced::alignment::Vertical::Center,
                ..Text::default()
            });
        }
        vec![frame.into_geometry()]
    }
}

/// Restart / play / pause / stop / previous / next and the speed slider.
pub fn controls(pl: &Player) -> Element<'_, App> {
    row![
        button::icon_button(lucide::ROTATE_CCW)
            .variant(button::Variant::Outline)
            .on_press(App::Kanji(super::Msg::Player(PlayerMsg::Restart)))
            .tooltip("Restart"),
        button::icon_button(if pl.playing { lucide::PAUSE } else { lucide::PLAY })
            .variant(button::Variant::Outline)
            .on_press(App::Kanji(super::Msg::Player(if pl.playing { PlayerMsg::Pause } else { PlayerMsg::Play })))
            .tooltip(if pl.playing { "Pause" } else { "Play" }),
        button::icon_button(lucide::SQUARE)
            .variant(button::Variant::Outline)
            .on_press(App::Kanji(super::Msg::Player(PlayerMsg::Stop)))
            .tooltip("Stop"),
        button::icon_button(lucide::SKIP_BACK)
            .variant(button::Variant::Outline)
            .on_press(App::Kanji(super::Msg::Player(PlayerMsg::Prev)))
            .tooltip("Previous stroke"),
        text(format!("{:02}", pl.pos.floor() as u32)).size(12),
        button::icon_button(lucide::SKIP_FORWARD)
            .variant(button::Variant::Outline)
            .on_press(App::Kanji(super::Msg::Player(PlayerMsg::Next)))
            .tooltip("Next stroke"),
        text("Speed:").size(12),
        slider(1.0..=10.0, pl.speed as f32, |v| App::Kanji(super::Msg::Player(PlayerMsg::Speed(v.round() as u32)))).step(1.0).width(Fill),
    ]
        .spacing(4)
        .align_y(iced::Center)
        .into()
}
