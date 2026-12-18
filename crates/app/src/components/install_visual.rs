//! Compact packet streams and a progress bar, painted without changing layout each frame.
use gpui_kit::*;
use std::{sync::OnceLock, time::Instant};

pub(crate) fn time(animate: bool) -> f32 {
    static START: OnceLock<Instant> = OnceLock::new();
    if animate {
        START.get_or_init(Instant::now).elapsed().as_secs_f32()
    } else {
        0.
    }
}

pub(crate) fn signal(time: f32, ink: Hsla) -> impl IntoElement + Styled {
    canvas(
        move |_, window, _| {
            ["·", ":", "+"].map(|text| {
                window.text_system().shape_line(
                    text.into(),
                    px(12.),
                    &[TextRun {
                        len: text.len(),
                        font: font(super::tone::MONO),
                        color: ink,
                        background_color: None,
                        underline: None,
                        strikethrough: None,
                    }],
                    None,
                )
            })
        },
        move |bounds, glyphs, window, cx| {
            let width = f32::from(bounds.size.width);
            let center = width / 2.;
            for lane in 0..3 {
                for cell in 0..(width / 16.) as usize {
                    let x = cell as f32 * 16. + 4.;
                    if (x - center).abs() < 48. {
                        continue;
                    }
                    let distance = (x - center).abs();
                    let phase = (distance / 140. + time / 2.8 + lane as f32 / 3.).fract();
                    let level = if phase < 0.12 {
                        2
                    } else if phase < 0.25 {
                        1
                    } else {
                        0
                    };
                    let _ = glyphs[level].paint(
                        bounds.origin + point(px(x), px(24. + lane as f32 * 20.)),
                        px(16.),
                        TextAlign::Left,
                        None,
                        window,
                        cx,
                    );
                }
            }
        },
    )
}

pub(crate) fn bar(
    percent: Option<u64>,
    time: f32,
    animate: bool,
    ink: Hsla,
    track: Hsla,
) -> impl IntoElement + Styled {
    canvas(
        |_, _, _| (),
        move |bounds, _, window, _| {
            let mut background = fill(bounds, track);
            background.corner_radii = px(2.).into();
            window.paint_quad(background);
            let width = f32::from(bounds.size.width);
            let (left, right) = match percent {
                Some(percent) => (0., width * percent.min(100) as f32 / 100.),
                None if animate => {
                    let position = ((time / 1.7).fract() * 1.28 - 0.28) * width;
                    (position.max(0.), (position + width * 0.28).min(width))
                }
                None => (width * 0.36, width * 0.64),
            };
            if right > left {
                let mut foreground = fill(
                    Bounds::new(
                        bounds.origin + point(px(left), px(0.)),
                        size(px(right - left), bounds.size.height),
                    ),
                    ink,
                );
                foreground.corner_radii = px(2.).into();
                window.paint_quad(foreground);
            }
        },
    )
}
