use ruffle_core::scaleform::{ExternalImage, ScaleformHost};
use ruffle_render::bitmap::{Bitmap, BitmapFormat};

/// Supplies one picture, for each name that starts with `picture`. Its left half is red and its right half green.
pub struct TestScaleformHost;

impl TestScaleformHost {
    fn picture() -> Bitmap<'static> {
        let row = [[255, 0, 0, 255]; 4]
            .into_iter()
            .chain([[0, 255, 0, 255]; 4]);
        let pixels: Vec<u8> = row.cycle().take(8 * 4).flatten().collect();
        Bitmap::new(8, 4, BitmapFormat::Rgba, pixels)
    }
}

impl ScaleformHost for TestScaleformHost {
    fn external_image(&self, image: &ExternalImage) -> Option<Bitmap<'static>> {
        image.file_name.starts_with("picture").then(Self::picture)
    }

    fn load_image(&self, url: &str) -> Option<Bitmap<'static>> {
        url.starts_with("img://picture").then(Self::picture)
    }
}
