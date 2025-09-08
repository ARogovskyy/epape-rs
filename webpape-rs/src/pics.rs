use core::ops::Deref;

use bitvec::{order::Msb0, BitArr};
use embedded_graphics::{
    geometry::OriginDimensions,
    image::GetPixel,
    pixelcolor::Rgb888,
    prelude::{Point, RgbColor, Size},
};
use epape_rs::protocol::{DataType, DataVer};
use palette::{rgb::Rgb, FromColor, Hsv, Srgb};

use crate::util::DataVerExt;

// IMAGE_WIDTH * IMAGE_HEIGHT pixels, 2 bits per pixel (in case red is used)
pub const IMAGE_WIDTH: usize = 296;
pub const IMAGE_HEIGHT: usize = 128;
pub const IMAGE_BPP: usize = 2;
pub const IMAGE_BUFFER_SPACE_BITS: usize = IMAGE_WIDTH * IMAGE_HEIGHT * IMAGE_BPP;

pub struct EPaperTagDataRef<T: Deref<Target = EPaperPic>>(pub T);

impl<T: Deref<Target = EPaperPic>> Deref for EPaperTagDataRef<T> {
    type Target = [u8];

    fn deref(&self) -> &Self::Target {
        self.0.buffer.as_raw_slice()
    }
}

type RawImageBuffer = BitArr!(for IMAGE_BUFFER_SPACE_BITS, in u8, Msb0);

/// The image format consists of a sequence of "color planes", each of which
/// consists of [`IMAGE_WIDTH`]*[`IMAGE_HEIGHT`] bits.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum EPaperFormat {
    /// One color plane (usually black)
    ImgRaw1Bpp,
    /// Two color planes (black and red)
    #[default]
    ImgRaw2Bpp,
}

#[derive(Default)]
pub struct EPaperPic {
    buffer: RawImageBuffer,
    format: EPaperFormat,
    data_ver: DataVer,
}

impl EPaperPic {
    pub fn buffer(&self) -> &[u8] {
        match self.format {
            EPaperFormat::ImgRaw1Bpp => {
                &self.buffer.as_raw_slice()[..IMAGE_WIDTH * IMAGE_HEIGHT / 8]
            }
            EPaperFormat::ImgRaw2Bpp => self.buffer.as_raw_slice(),
        }
    }
    pub fn buffer_mut(&mut self) -> &mut [u8] {
        match self.format {
            EPaperFormat::ImgRaw1Bpp => {
                &mut self.buffer.as_raw_mut_slice()[..IMAGE_WIDTH * IMAGE_HEIGHT / 8]
            }
            EPaperFormat::ImgRaw2Bpp => self.buffer.as_raw_mut_slice(),
        }
    }
    pub fn format(&self) -> EPaperFormat {
        self.format
    }
    pub fn set_format(&mut self, format: EPaperFormat) {
        self.format = format;
    }
    pub fn data_ver(&self) -> DataVer {
        self.data_ver
    }
}

impl From<EPaperFormat> for DataType {
    fn from(value: EPaperFormat) -> Self {
        match value {
            EPaperFormat::ImgRaw1Bpp => DataType::ImgRaw1Bpp,
            EPaperFormat::ImgRaw2Bpp => DataType::ImgRaw2Bpp,
        }
    }
}

pub struct WrongSizeError {
    pub actual_w: u32,
    pub actual_h: u32,
}

impl defmt::Format for WrongSizeError {
    fn format(&self, fmt: defmt::Formatter) {
        defmt::write!(
            fmt,
            "Image had wrong size. Expected ({},{}) but got ({},{})",
            IMAGE_WIDTH,
            IMAGE_HEIGHT,
            self.actual_w,
            self.actual_h
        );
    }
}

pub fn convert_pic(bmp_data: &[u8], out_data: &mut EPaperPic) -> Result<(), WrongSizeError> {
    let bmp = tinybmp::Bmp::<Rgb888>::from_slice(bmp_data).unwrap();

    if bmp.size()
        != Size::new(
            IMAGE_WIDTH.try_into().unwrap(),
            IMAGE_HEIGHT.try_into().unwrap(),
        )
    {
        return Err(WrongSizeError {
            actual_w: bmp.size().width,
            actual_h: bmp.size().height,
        });
    }

    out_data.format = EPaperFormat::ImgRaw1Bpp;
    let mut c = 0;
    for x in (0..bmp.size().width).rev() {
        for y in 0..bmp.size().height {
            let pix = bmp
                .pixel(Point::new(x.try_into().unwrap(), y.try_into().unwrap()))
                .unwrap();
            let pix: Rgb<_, f32> = Srgb::new(pix.r(), pix.g(), pix.b()).into_format();
            let pix = Hsv::from_color(pix);
            // reset the pixel to white first
            out_data.buffer.set(c, false);
            out_data.buffer.set(IMAGE_WIDTH * IMAGE_HEIGHT + c, false);
            if pix.saturation >= 0.5 {
                // interpret as red
                out_data.buffer.set(IMAGE_WIDTH * IMAGE_HEIGHT + c, true);
                out_data.format = EPaperFormat::ImgRaw2Bpp;
            } else if pix.value <= 0.5 {
                // interpret as black
                out_data.buffer.set(c, true);
            }
            c += 1;
        }
    }

    out_data.data_ver = DataVer::compute(out_data.buffer.as_raw_slice());

    Ok(())
}
