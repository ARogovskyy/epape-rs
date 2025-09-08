use std::{ops::Deref, path::Path};

use anyhow::Context;
use zune_image::{codecs::qoi::zune_core::colorspace::ColorSpace, image::Image};

use bitvec::{bitvec, order::Msb0};

pub struct EPaperTagDataRef<T: Deref<Target = EPaperPic>>(pub T);

impl<T: Deref<Target = EPaperPic>> Deref for EPaperTagDataRef<T> {
    type Target = [u8];

    fn deref(&self) -> &Self::Target {
        &self.0.data
    }
}

pub enum EPaperColorspace {
    BlackWhite,
    BlackWhiteRed,
}

pub struct EPaperPic {
    pub data: Vec<u8>,
    pub format: EPaperColorspace,
}

pub fn load_and_convert(path: &Path) -> anyhow::Result<EPaperPic> {
    let img = Image::open(path).context("Opening or decoding image")?;
    convert_pic(img)
}

pub fn convert_pic(mut img: Image) -> anyhow::Result<EPaperPic> {
    let grayscale = img.colorspace().is_grayscale();
    let bpp = if grayscale { 1 } else { 2 };
    img.convert_color(ColorSpace::HSV)?;

    let saturation: &[u8] = img.channels_ref(true)[1].reinterpret_as().unwrap();
    let value: &[u8] = img.channels_ref(true)[2].reinterpret_as().unwrap();
    let mut res = bitvec![u8, Msb0; 0; img.dimensions().0 * img.dimensions().1 * bpp];
    let mut c = 0;
    for x in (0..img.dimensions().0).rev() {
        for y in 0..img.dimensions().1 {
            let pos = y * img.dimensions().0 + x;
            if !grayscale && saturation[pos] >= 128 {
                // interpret as red
                res.set(296 * 128 + c, true);
            } else if value[pos] <= 128 {
                // interpret as black
                res.set(c, true);
            }
            c += 1;
        }
    }
    Ok(EPaperPic {
        data: res.into_vec(),
        format: match grayscale {
            true => EPaperColorspace::BlackWhite,
            false => EPaperColorspace::BlackWhiteRed,
        },
    })
}
