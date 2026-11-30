//! The brand marks, decoded once and shared by every surface that draws them.
use gpui_kit::{App, Image, ImageFormat, ImageSource, component::ActiveTheme};
use std::sync::Arc;

/// The wordmark and the compact mark, each in its dark and light cut.
#[derive(Clone)]
pub struct Brand {
    wordmark: [Arc<Image>; 2],
    mark: [Arc<Image>; 2],
}

impl Brand {
    pub fn new() -> Self {
        let asset = |bytes: &[u8]| Arc::new(Image::from_bytes(ImageFormat::Svg, bytes.to_vec()));
        Self {
            wordmark: [
                asset(include_bytes!("../../assets/klyro-wordmark-dark.svg")),
                asset(include_bytes!("../../assets/klyro-wordmark-light.svg")),
            ],
            mark: [
                asset(include_bytes!("../../assets/klyro-mark-dark.svg")),
                asset(include_bytes!("../../assets/klyro-mark-light.svg")),
            ],
        }
    }

    /// The full wordmark for the current appearance.
    pub fn wordmark(&self, cx: &App) -> ImageSource {
        self.wordmark[Self::cut(cx)].clone().into()
    }

    /// The square mark, for the collapsed rail and the agent signature.
    pub fn mark(&self, cx: &App) -> ImageSource {
        self.mark[Self::cut(cx)].clone().into()
    }

    fn cut(cx: &App) -> usize {
        usize::from(!cx.theme().is_dark())
    }
}

impl Default for Brand {
    fn default() -> Self {
        Self::new()
    }
}
