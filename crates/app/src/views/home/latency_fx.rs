//! Short transitions scoped to one visible service tile.
use crate::components::palette;
use gpui_kit::{component::*, *};
use std::time::Instant;

#[derive(Default)]
struct Reading {
    current: Option<String>,
    transition: Option<(Instant, String)>,
    sweep: Option<Instant>,
}

pub(super) struct Frame {
    text: Option<String>,
    scatter: f32,
    pub(super) glint: Option<f32>,
}

impl Reading {
    fn sample(
        &mut self,
        next: Option<String>,
        now: Instant,
        animate: bool,
        loading: bool,
    ) -> Frame {
        // Finish a short check's sweep and repeat for as long as the check runs.
        const SWEEP: f32 = 1.15;
        if !animate {
            self.sweep = None;
        } else if self
            .sweep
            .is_none_or(|start| now.duration_since(start).as_secs_f32() >= SWEEP)
        {
            self.sweep = loading.then_some(now);
        }
        let glint = self
            .sweep
            .map(|start| now.duration_since(start).as_secs_f32() / SWEEP);
        if self.current != next {
            let old = std::mem::replace(&mut self.current, next);
            self.transition = old.map(|text| (now, text));
        }
        if !animate || self.current.is_none() {
            self.transition = None;
        }
        if let Some((start, old)) = &self.transition {
            let elapsed = now.duration_since(*start).as_secs_f32();
            if elapsed < 0.78 {
                let phase = elapsed / 0.78;
                return Frame {
                    text: if phase < 0.5 {
                        Some(old.clone())
                    } else {
                        self.current.clone()
                    },
                    scatter: (1. - (phase * 2. - 1.).abs()).powf(1.3),
                    glint,
                };
            }
            self.transition = None;
        }
        Frame {
            text: self.current.clone(),
            scatter: 0.,
            glint,
        }
    }
}

pub(super) fn frame(
    id: &str,
    next: Option<String>,
    loading: bool,
    window: &mut Window,
    cx: &mut App,
) -> Frame {
    let animate = window.is_window_active() && !cx.reduce_motion();
    let state = window.use_keyed_state(SharedString::from(format!("latency-{id}")), cx, |_, _| {
        Reading::default()
    });
    let (frame, changing) = state.update(cx, |reading, _| {
        let frame = reading.sample(next, Instant::now(), animate, loading);
        (frame, reading.transition.is_some())
    });
    if changing || frame.glint.is_some() {
        window.request_animation_frame();
    }
    frame
}

impl Frame {
    pub(super) fn value(self, accent: Hsla, cx: &App) -> Div {
        let line = div()
            .text_size(px(30.))
            .line_height(relative(1.))
            .font_weight(FontWeight::MEDIUM);
        let Some(text) = self.text else {
            return line.text_color(palette::muted()).child("—");
        };
        if self.scatter == 0. {
            return line.child(text);
        }
        // Keep Fluent's unit and directional markers intact outside the digit mask.
        let Some(last) = text.rfind(|c: char| c.is_ascii_digit()) else {
            return line.child(text);
        };
        let digits = text[..=last].to_owned();
        let unit = text[last + 1..].to_owned();
        let fade = (self.scatter * 3.).min(1.);
        let ink = cx.theme().foreground;
        line.relative()
            .h_flex()
            .child(div().opacity(1. - fade).child(digits.clone()))
            .child(unit)
            .child(
                canvas(
                    |_, _, _| (),
                    move |bounds, _, window, _| {
                        paint_digits(bounds, &digits, self.scatter, ink, accent, window);
                    },
                )
                .absolute()
                .inset_0(),
            )
    }
}

// Five columns per digit. The mask is visible only during the pixel transition.
const MASK: [[u8; 7]; 10] = [
    [14, 17, 17, 17, 17, 17, 14],
    [4, 12, 4, 4, 4, 4, 14],
    [14, 17, 1, 2, 4, 8, 31],
    [30, 1, 1, 14, 1, 1, 30],
    [2, 6, 10, 18, 31, 2, 2],
    [31, 16, 16, 30, 1, 1, 30],
    [14, 16, 16, 30, 17, 17, 14],
    [31, 1, 2, 4, 8, 8, 8],
    [14, 17, 17, 14, 17, 17, 14],
    [14, 17, 17, 15, 1, 1, 14],
];

fn paint_digits(
    bounds: Bounds<Pixels>,
    text: &str,
    scatter: f32,
    ink: Hsla,
    accent: Hsla,
    window: &mut Window,
) {
    let spread = scatter * scatter;
    let alpha = (scatter * 3.).min(1.) * (1. - 0.75 * spread);
    for (i, digit) in text.bytes().filter(u8::is_ascii_digit).enumerate() {
        for (row, bits) in MASK[(digit - b'0') as usize].iter().enumerate() {
            for col in 0..5 {
                if bits & (16 >> col) == 0 {
                    continue;
                }
                let seed = (i * 37 + row * 5 + col) as f32;
                let x = i as f32 * 17. + col as f32 * 3. + spread * 6. * (seed * 7.).sin();
                let y = 5. + row as f32 * 3. + spread * 9. * (seed * 13.).cos();
                let color = if spread > 0.3 && col == row % 5 {
                    accent
                } else {
                    ink
                };
                let side = px(3. - spread * 0.8);
                window.paint_quad(fill(
                    Bounds::new(bounds.origin + point(px(x), px(y)), size(side, side)),
                    color.opacity(alpha),
                ));
            }
        }
    }
}

pub(super) fn glint(progress: f32, color: Hsla) -> impl IntoElement {
    canvas(
        |_, _, _| (),
        move |bounds, _, window, _| {
            let width = f32::from(bounds.size.width);
            let center = (width + 160.) * progress - 80.;
            let strength = (progress * std::f32::consts::PI).sin();
            let bottom = bounds.bottom() - px(1.);
            for x in (16..(width as usize).saturating_sub(16)).step_by(4) {
                let distance = (x as f32 - center) / 96.;
                if distance.abs() >= 1. {
                    continue;
                }
                let intensity = (1. - distance * distance).powi(2) * strength;
                let left = bounds.left() + px(x as f32);
                let tint = linear_gradient(
                    180.,
                    linear_color_stop(color.opacity(0.), 0.),
                    linear_color_stop(color.opacity(0.19 * intensity), 1.),
                );
                window.paint_quad(fill(
                    Bounds::new(point(left, bottom - px(48.)), size(px(4.), px(48.))),
                    tint,
                ));
                window.paint_quad(fill(
                    Bounds::new(point(left, bottom), size(px(4.), px(1.))),
                    color.opacity(0.92 * intensity),
                ));
            }
        },
    )
    .absolute()
    .inset_0()
}

#[cfg(test)]
mod tests {
    use super::Reading;
    use std::time::{Duration, Instant};

    #[test]
    fn loading_repeats_sweep_but_only_changed_digits_scatter() {
        let mut reading = Reading::default();
        let start = Instant::now();
        let mut sample = |ms, value: &str, loading, animate| {
            reading.sample(
                Some(value.into()),
                start + Duration::from_millis(ms),
                animate,
                loading,
            )
        };
        for ms in [0, 500, 1200, 1700] {
            let frame = sample(ms, "42", true, true);
            assert!(frame.glint.is_some());
            assert_eq!(frame.scatter, 0.);
        }
        assert_eq!(sample(1800, "42", false, true).scatter, 0.);
        assert!(sample(2400, "42", false, true).glint.is_none());
        sample(2500, "56", false, true);
        let changed = sample(2890, "56", false, true);
        assert!(changed.scatter > 0.9 && changed.glint.is_none());
        assert_eq!(sample(3400, "56", false, true).scatter, 0.);
        let quiet = sample(3500, "77", true, false);
        assert!(quiet.glint.is_none() && quiet.scatter == 0.);
    }
}
