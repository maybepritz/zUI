use gpui_kit::component::ActiveTheme;
use gpui_kit::gpui::{
    self, AbsoluteLength, DevicePixels, Global, ImageSource, Img, RenderImage, Styled, SvgSize,
};
use std::{collections::HashMap, sync::Arc};

#[derive(Default)]
struct LogoCache(HashMap<(i32, bool), Arc<RenderImage>>);
impl Global for LogoCache {}

/// Растеризуем знак под физический размер окна. Уменьшение одной большой
/// текстуры до 40 px теряет сглаживание на диагоналях и скруглениях.
pub fn logo(side: impl Into<AbsoluteLength>) -> Img {
    let side = side.into();
    gpui::img(ImageSource::Custom(Arc::new(move |window, cx| {
        let pixels = f32::from(side.to_pixels(window.rem_size())) * window.scale_factor();
        let n = pixels.round().max(1.) as i32;
        let dark = cx.theme().mode.is_dark();
        let key = (n, dark);
        if let Some(image) = cx.default_global::<LogoCache>().0.get(&key) {
            return Some(Ok(image.clone()));
        }
        let renderer = cx.svg_renderer();
        let edge = DevicePixels(n);
        let mark: &[u8] = if dark {
            include_bytes!("../../assets/mark-white.svg")
        } else {
            include_bytes!("../../assets/mark.svg")
        };
        let result = renderer.parse_svg(mark).and_then(|svg| {
            renderer.render_parsed(&svg, SvgSize::ExactSize(gpui::size(edge, edge)))
        });
        Some(
            result
                .inspect(|image| {
                    cx.default_global::<LogoCache>()
                        .0
                        .insert(key, image.clone());
                })
                .map_err(Into::into),
        )
    })))
    .size(side)
}
