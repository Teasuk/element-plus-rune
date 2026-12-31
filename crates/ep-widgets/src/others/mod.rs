//! Element Plus `Others` category components (`Divider`, `Watermark`).

pub mod divider;
pub mod watermark;

pub use divider::{Divider, DividerBorderStyle, DividerContentPosition, DividerDirection};
pub use watermark::{
    DEFAULT_WATERMARK_FONT_GAP, DEFAULT_WATERMARK_FONT_SIZE, DEFAULT_WATERMARK_FONT_WEIGHT,
    DEFAULT_WATERMARK_GAP, DEFAULT_WATERMARK_HEIGHT, DEFAULT_WATERMARK_OPACITY,
    DEFAULT_WATERMARK_ROTATE, DEFAULT_WATERMARK_WIDTH, DEFAULT_WATERMARK_Z_INDEX, Watermark,
    WatermarkFont, WatermarkImage, WatermarkPart, WatermarkTextAlign,
};
