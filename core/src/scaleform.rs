//! Playing movies made for Scaleform GFx, the Flash player inside many games.
//!
//! Scaleform's exporter turns an SWF into a GFX file, which has the same structure. It differs
//! in two tags, which the [`swf`] crate reads, and in what a movie may expect of its player:
//!
//! - Bitmaps are in files of their own. The game supplies their pixels, and may supply a
//!   picture of its own, such as a map, by the name of the bitmap.
//! - `Loader.load("img://name")` asks the game for a picture. A second address, `imgps://`,
//!   asks for one that it supplies later.
//! - The classes of the package `scaleform.gfx` control things that Flash Player doesn't have.
//!   A movie contains these classes with methods that do nothing, and Scaleform replaces
//!   them. `avm2::scaleform` does the same.
//!
//! A program that embeds Ruffle turns this on with [`PlayerBuilder::with_scaleform`], and
//! supplies the pictures. The behavior follows Autodesk's documentation, "Scaleform Help":
//! <https://help.autodesk.com/cloudhelp/ENU/Scaleform-Help/scaleform_help/as3_reference.html>.
//!
//! [`PlayerBuilder::with_scaleform`]: crate::PlayerBuilder::with_scaleform

use ruffle_render::bitmap::{Bitmap, BitmapFormat, BitmapHandle, BitmapSize};
use std::fmt;
use std::rc::Rc;

/// What a movie made for Scaleform expects of the program that plays it.
///
/// Pictures have premultiplied alpha, as everywhere in Ruffle.
pub trait ScaleformHost {
    /// Supplies a bitmap of the movie. Returns `None` if there is none, which leaves it transparent.
    ///
    /// The picture may have any size. The movie draws it in the size that
    /// [`ExternalImage`] states. This is called when the bitmap is first used, and again
    /// each time ActionScript makes a `BitmapData` of it.
    fn external_image(&self, image: &ExternalImage) -> Option<Bitmap<'static>>;

    /// Tells which texture shapes draw the bitmap with, once there is one.
    ///
    /// A program can update that texture at any time, for a picture that changes.
    fn external_image_registered(&self, _image: &ExternalImage, _texture: &BitmapHandle) {}

    /// Supplies the picture for an `img://` or `imgps://` address, or `None` to report an error to the movie.
    fn load_image(&self, url: &str) -> Option<Bitmap<'static>>;
}

/// Whether Scaleform asks the program for this address rather than opening it.
pub(crate) fn is_image_url(url: &str) -> bool {
    let scheme = url.split_once("://").map(|(scheme, _)| scheme);
    scheme.is_some_and(|s| s.eq_ignore_ascii_case("img") || s.eq_ignore_ascii_case("imgps"))
}

/// A bitmap that a movie has in a file of its own.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ExternalImage {
    pub file_name: String,

    /// The bitmap's linkage name.
    pub export_name: String,

    /// The size in which the movie draws the bitmap, in pixels.
    pub width: u32,
    pub height: u32,
}

/// An [`ExternalImage`] along with who supplies its pixels.
#[derive(Clone)]
pub struct ExternalBitmap {
    pub image: Rc<ExternalImage>,
    pub host: Rc<dyn ScaleformHost>,
}

impl fmt::Debug for ExternalBitmap {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.image.fmt(f)
    }
}

impl ExternalBitmap {
    pub fn size(&self) -> BitmapSize {
        BitmapSize {
            width: self.image.width,
            height: self.image.height,
        }
    }

    /// The picture in its own size, for shapes. They are drawn with texture coordinates from 0
    /// to 1, so the renderer scales it.
    pub fn picture(&self) -> Bitmap<'static> {
        self.host.external_image(&self.image).unwrap_or_else(|| {
            tracing::warn!("No picture for {:?}", self.image);
            let (width, height) = (self.image.width, self.image.height);
            let pixels =
                vec![0; BitmapFormat::Rgba.length_for_size(width as usize, height as usize)];
            Bitmap::new(width, height, BitmapFormat::Rgba, pixels)
        })
    }

    /// The picture in the size that the movie expects, for ActionScript.
    pub fn scaled_picture(&self) -> Bitmap<'static> {
        let picture = self.picture();
        if (picture.width(), picture.height()) == (self.image.width, self.image.height) {
            return picture;
        }
        scale(picture, self.image.width, self.image.height)
    }
}

/// Scales a picture. Each new pixel is the mean of the part of the picture that it covers.
fn scale(picture: Bitmap<'static>, width: u32, height: u32) -> Bitmap<'static> {
    let picture = picture.to_rgba();
    let (old_width, old_height) = (picture.width(), picture.height());
    let length = BitmapFormat::Rgba.length_for_size(width as usize, height as usize);
    let mut pixels = Vec::with_capacity(length);
    if old_width == 0 || old_height == 0 {
        pixels.resize(length, 0);
        return Bitmap::new(width, height, BitmapFormat::Rgba, pixels);
    }

    /// The old pixels that a new one covers, with the length covered of each.
    fn covered(new: u32, new_size: u32, old_size: u32) -> impl Iterator<Item = (u32, f64)> + Clone {
        let ratio = f64::from(old_size) / f64::from(new_size);
        let (start, end) = (f64::from(new) * ratio, f64::from(new + 1) * ratio);
        (start as u32..(end.ceil() as u32).min(old_size)).map(move |old| {
            let covered = end.min(f64::from(old + 1)) - start.max(f64::from(old));
            (old, covered.max(0.0))
        })
    }

    let data = picture.data();
    for y in 0..height {
        let rows = covered(y, height, old_height);
        for x in 0..width {
            let mut sum = [0.0; 4];
            let mut area = 0.0;
            for (row, row_weight) in rows.clone() {
                for (column, column_weight) in covered(x, width, old_width) {
                    let weight = row_weight * column_weight;
                    let start = (row as usize * old_width as usize + column as usize) * 4;
                    for (sum, value) in sum.iter_mut().zip(&data[start..start + 4]) {
                        *sum += f64::from(*value) * weight;
                    }
                    area += weight;
                }
            }
            pixels.extend(sum.map(|sum| (sum / area).round() as u8));
        }
    }
    Bitmap::new(width, height, BitmapFormat::Rgba, pixels)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn gray(width: u32, height: u32, values: &[u8]) -> Bitmap<'static> {
        let pixels: Vec<u8> = values.iter().flat_map(|v| [*v; 4]).collect();
        Bitmap::new(width, height, BitmapFormat::Rgba, pixels)
    }

    #[test]
    fn scaling() {
        let smaller = scale(gray(4, 1, &[0, 100, 20, 40]), 2, 1);
        assert_eq!(smaller.data(), gray(2, 1, &[50, 30]).data());
        // The middle pixel covers half of each old one.
        let odd = scale(gray(2, 1, &[0, 100]), 3, 1);
        assert_eq!(odd.data(), gray(3, 1, &[0, 50, 100]).data());
        let larger = scale(gray(1, 2, &[10, 20]), 1, 4);
        assert_eq!(larger.data(), gray(1, 4, &[10, 10, 20, 20]).data());
    }

    #[test]
    fn addresses() {
        assert!(is_image_url("img://ii?id=5") && is_image_url("IMGPS://x"));
        assert!(!is_image_url("img.png") && !is_image_url("https://img://"));
    }
}
