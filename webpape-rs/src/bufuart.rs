use defmt::Format;
use embassy_executor::Spawner;
use embassy_sync::{
    blocking_mutex::raw::NoopRawMutex,
    pipe::{Pipe, Reader, Writer},
};
use embedded_io_async::{Read, Write};
use epape_rs::ExactIOAdapter;
use esp_hal::{
    uart::{Uart, UartRx, UartTx},
    Async,
};
use static_cell::StaticCell;

pub struct BufferedUART {
    rx: Reader<'static, NoopRawMutex, UART_RX_PIPE_SIZE>,
    tx: UartTx<'static, Async>,
}

// TODO: encapsulate lower level IO errors into this
#[derive(Format, Debug)]
pub struct IOError;

impl ExactIOAdapter for BufferedUART {
    type Error = IOError;

    #[allow(refining_impl_trait)]
    async fn read_exact_async<'a>(&'a mut self, buf: &'a mut [u8]) -> Result<(), Self::Error> {
        self.rx.read_exact(buf).await.map_err(|_| IOError)
    }

    #[allow(refining_impl_trait)]
    async fn write_all_async<'a>(&'a mut self, buf: &'a [u8]) -> Result<(), Self::Error> {
        self.tx.write_all(buf).await.map_err(|_| IOError)
    }
}

#[embassy_executor::task]
async fn fast_consume_rx(
    mut rx: UartRx<'static, Async>,
    mut writer: Writer<'static, NoopRawMutex, UART_RX_PIPE_SIZE>,
) {
    let mut buf: [u8; 4] = [0; 4];
    loop {
        let Ok(num_read) = rx.read_async(&mut buf).await else {
            return;
        };
        writer.write_all(&buf[0..num_read]).await.ok();
    }
}

const UART_RX_PIPE_SIZE: usize = 1024;

static PIPE: StaticCell<Pipe<NoopRawMutex, UART_RX_PIPE_SIZE>> = StaticCell::new();

pub fn with_buffer(uart: Uart<'static, Async>, spawner: &Spawner) -> BufferedUART {
    let (rx, tx) = uart.split();
    let pipe = PIPE.init_with(Pipe::new);
    let (reader, writer) = pipe.split();
    spawner.must_spawn(fast_consume_rx(rx, writer));
    BufferedUART { rx: reader, tx }
}
