use core::str;

use defmt::{error, info};
use doublebuf::Accessor;
use embassy_time::{TimeoutError, Timer, WithTimeout};
use epape_rs::protocol::DataVer;
use reqwless::{
    request::{Method, RequestBuilder},
    response::StatusCode,
};

use crate::{
    network::HttpClient,
    pics::{convert_pic, EPaperPic, WrongSizeError, IMAGE_HEIGHT, IMAGE_WIDTH},
    util::DataVerExt,
};

/// Should be large enough to hold the whole response image in-memory.
/// We compute this using our nominal image sizes (BMP is uncompressed)
/// and add some extra bits for the HTTP & BMP headers
pub const HTTP_BUFFER_SIZE: usize = IMAGE_WIDTH * IMAGE_HEIGHT * 3 + 4096;

const HTTP_REQ_TIMEOUT: embassy_time::Duration = embassy_time::Duration::from_secs(8);

static HTTP_BUFFER: static_cell::ConstStaticCell<[u8; HTTP_BUFFER_SIZE]> =
    static_cell::ConstStaticCell::new([0; HTTP_BUFFER_SIZE]);

enum WebError {
    Request(reqwless::Error),
    Status(StatusCode),
    BodyRead(reqwless::Error),
    ImageProcess(WrongSizeError),
    WrongOrMissingMIMEType,
    WrongRawSizeError { expected: usize, actual: usize },
}

enum ImageFormat {
    Bmp,
    Raw2Bpp,
}

impl TryFrom<&[u8]> for ImageFormat {
    type Error = ();

    fn try_from(value: &[u8]) -> Result<Self, Self::Error> {
        Ok(match value {
            b"image/bmp" => ImageFormat::Bmp,
            b"image/vnd.webpaper.2bpp" => ImageFormat::Raw2Bpp,
            _ => return Err(()),
        })
    }
}

async fn update(
    http_client: &mut HttpClient,
    web_url: &str,
    http_resp_buf: &mut [u8],
    updater: &Accessor<'static, Option<EPaperPic>>,
) -> Result<DataVer, WebError> {
    info!("Requesting image...");
    let mut req = http_client
        .request(Method::GET, web_url)
        .await
        .map_err(WebError::Request)?
        .headers(&[("Accept", "image/bmp, image/vnd.webpaper.raw2bpp")]);
    let resp = req.send(http_resp_buf).await.map_err(WebError::Request)?;
    if !resp.status.is_successful() {
        return Err(WebError::Status(resp.status));
    }
    let Some(img_format) = resp
        .headers()
        .find(|(k, _)| k.eq_ignore_ascii_case("content-type"))
        .and_then(|(_, v)| ImageFormat::try_from(v).ok())
    else {
        return Err(WebError::WrongOrMissingMIMEType);
    };
    let body = resp
        .body()
        .read_to_end()
        .await
        .map_err(WebError::BodyRead)?;

    let mut pic = updater.write();
    let pic = pic.get_or_insert_default();

    match img_format {
        ImageFormat::Bmp => convert_pic(body, pic).map_err(WebError::ImageProcess)?,
        ImageFormat::Raw2Bpp => {
            pic.set_format(crate::pics::EPaperFormat::ImgRaw2Bpp);
            if pic.buffer_mut().len() != body.len() {
                return Err(WebError::WrongRawSizeError {
                    expected: pic.buffer_mut().len(),
                    actual: body.len(),
                });
            }
            pic.buffer_mut().copy_from_slice(body);
        }
    };
    Ok(pic.data_ver())
}

#[embassy_executor::task]
pub async fn updater(mut http_client: HttpClient, updater: Accessor<'static, Option<EPaperPic>>) {
    let config = crate::config::expect_config().clone();
    let web_url = config.url;
    info!(
        "Fetching image from {} every {} seconds",
        web_url, config.image_refresh_secs
    );

    let http_resp_buf = HTTP_BUFFER.take();

    loop {
        if esp_wifi::wifi::sta_state() != esp_wifi::wifi::WifiState::StaConnected {
            Timer::after_secs(config.image_refresh_secs).await;
            continue;
        }
        match update(&mut http_client, &web_url, http_resp_buf, &updater)
            .with_timeout(HTTP_REQ_TIMEOUT)
            .await
        {
            Err(TimeoutError) => {
                error!("Fetching image timed out")
            }
            Ok(Err(WebError::Request(err))) => {
                error!("Error performing HTTP request: {}", err)
            }
            Ok(Err(WebError::Status(status))) => error!("HTTP response status {}", status),
            Ok(Err(WebError::BodyRead(err))) => error!("Error reading HTTP response: {}", err),
            Ok(Err(WebError::ImageProcess(err))) => {
                error!("Error processing the returned image: {}", err)
            }
            Ok(Err(WebError::WrongOrMissingMIMEType)) => {
                error!("Server returned wrong or missing MIME type")
            }
            Ok(Err(WebError::WrongRawSizeError { expected, actual })) => error!(
                "Server returned wrong raw size: expected {} bytes, got {}",
                expected, actual
            ),
            Ok(Ok(new_data_ver)) => info!(
                "Successfully updated picture (new picture: {=u64:x})",
                new_data_ver.into_u64()
            ),
        };
        Timer::after_secs(config.image_refresh_secs).await;
    }
}
