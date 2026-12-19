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
    pub(super) sweep: Option<f32>,
}

impl Reading {
    fn sample(
        &mut self,
        next: Option<String>,
        now: Instant,
        animate: bool,
        loading: bool,
        delay: f32,
    ) -> Frame {
        // Finish a short check's sweep and repeat for as long as the check runs.
        const SWEEP: f32 = 1.9;
        if !animate {
            self.sweep = None;
        } else if self
            .sweep
            .is_none_or(|start| now.saturating_duration_since(start).as_secs_f32() >= SWEEP)
        {
            self.sweep = loading.then(|| {
                if self.sweep.is_some() {
                    now
                } else {
                    now + std::time::Duration::from_secs_f32(delay)
                }
            });
        }
        let sweep = self
            .sweep
            .map(|start| now.saturating_duration_since(start).as_secs_f32() / SWEEP);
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
                    sweep,
                };
            }
            self.transition = None;
        }
        Frame {
            text: self.current.clone(),
            scatter: 0.,
            sweep,
        }
    }
}

pub(super) fn frame(
    id: &str,
    index: usize,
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
        let frame = reading.sample(
            next,
            Instant::now(),
            animate,
            loading,
            index.min(4) as f32 * 0.1,
        );
        (frame, reading.transition.is_some())
    });
    if changing || frame.sweep.is_some() {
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

/// Пиксели стоят на сетке. По ней проходит световое пятно, которое
/// постепенно затухает перед скруглениями и не перекрывает текст.
fn edge_fade(x: f32, width: f32) -> f32 {
    ((x.min(width - x) - 6.) / 21.).clamp(0., 1.)
}

pub(super) fn pixel_sweep(progress: f32, color: Hsla) -> impl IntoElement {
    canvas(
        |_, _, _| (),
        move |bounds, _, window, _| {
            let width = f32::from(bounds.size.width);
            let center = (width + 144.) * progress - 72.;
            let bottom = bounds.bottom() - px(1.);
            let strength = (progress.min(1. - progress) * 8.).clamp(0., 1.);
            for column in (7..(width as usize).saturating_sub(5)).step_by(5) {
                let x = column as f32;
                let distance = x - center;
                if distance.abs() >= 90. {
                    continue;
                }
                let fade = strength * edge_fade(x, width);
                let left = bounds.left() + px(x);
                let halo = (1. - (distance / 90.).powi(2)).powi(2);
                // Оставляем свободным нижний угол под радиус рамки.
                let inset = ((16. - x.min(width - x)).max(0.) / 9.).powi(2) * 5.;
                let tint = linear_gradient(
                    180.,
                    linear_color_stop(color.opacity(0.), 0.),
                    linear_color_stop(color.opacity(0.18 * halo * fade), 1.),
                );
                window.paint_quad(fill(
                    Bounds::new(point(left, bottom - px(54.)), size(px(5.), px(54. - inset))),
                    tint,
                ));
                let peak = (-(distance / 42.).powi(2)).exp() * fade;
                for row in 0..4 {
                    let k = row as f32;
                    let shimmer = 0.75 + 0.25 * (x * 82. + k * 13. - progress * 12.).sin();
                    let alpha = peak * shimmer - 0.2 * k;
                    if alpha <= 0.02 || (row == 0 && inset > 2.) {
                        continue;
                    }
                    window.paint_quad(fill(
                        Bounds::new(
                            point(left, bottom - px(5. + k * 5.)),
                            size(px(2.7), px(2.7)),
                        ),
                        color.opacity(alpha),
                    ));
                }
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
    fn sweep_fades_at_both_corners() {
        for width in [160., 224., 352.] {
            assert_eq!(super::edge_fade(width / 2., width), 1.);
            for x in [0., 6., 12., 20., 27.] {
                assert_eq!(
                    super::edge_fade(x, width),
                    super::edge_fade(width - x, width)
                );
            }
            assert_eq!(super::edge_fade(6., width), 0.);
            assert!(super::edge_fade(12., width) < super::edge_fade(20., width));
        }
    }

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
                0.,
            )
        };
        for ms in [0, 500, 1900, 2500] {
            let frame = sample(ms, "42", true, true);
            assert!(frame.sweep.is_some());
            assert_eq!(frame.scatter, 0.);
        }
        assert_eq!(sample(2800, "42", false, true).scatter, 0.);
        assert!(sample(3900, "42", false, true).sweep.is_none());
        sample(4000, "56", false, true);
        let changed = sample(4390, "56", false, true);
        assert!(changed.scatter > 0.9 && changed.sweep.is_none());
        assert_eq!(sample(4900, "56", false, true).scatter, 0.);
        let quiet = sample(5000, "77", true, false);
        assert!(quiet.sweep.is_none() && quiet.scatter == 0.);
    }
}
