#![no_std]
#![no_main]

use defmt::{error, info};
use embassy_executor::Spawner;
use epape_rs::run_oepl_protocol;
use esp_hal::rng::Rng;
use esp_hal::timer::systimer::SystemTimer;
use esp_hal::timer::timg::TimerGroup;
use esp_hal::uart::Uart;
use esp_hal::{clock::CpuClock, uart::RxConfig};
use esp_wifi::wifi::ClientConfiguration;
use webpape_rs::bufuart::with_buffer;
use webpape_rs::network::{self};
use webpape_rs::tagdb::{self};
use webpape_rs::{config, web};

use {esp_backtrace as _, esp_println as _};

extern crate alloc;

const UART_READ_BUF_SIZE: usize = 64;

const HEAP_SIZE: usize = 72 * 1024;

esp_bootloader_esp_idf::esp_app_desc!();

#[esp_hal_embassy::main]
async fn main(spawner: Spawner) {
    // Step 1: Init HAL
    // We need to initialize the HAL first before we can even attempt to read the config
    let config = esp_hal::Config::default().with_cpu_clock(CpuClock::max());
    let peripherals = esp_hal::init(config);

    info!("HAL initialized");

    // Step 2: Read config
    if config::init().is_err() {
        error!("There was an error with the configuration, exiting");
        return;
    }
    let config = config::expect_config();
    let client_config = ClientConfiguration {
        ssid: config.wifi_ssid.clone(),
        password: config.wifi_password.clone(),
        ..Default::default()
    };

    info!("Our wifi SSID is {}", client_config.ssid);

    // Step 3: Init Embassy
    esp_alloc::heap_allocator!(size: HEAP_SIZE);

    let timer0 = SystemTimer::new(peripherals.SYSTIMER);
    esp_hal_embassy::init(timer0.alarm0);

    info!("Embassy initialized");

    // Step 4: Init network
    let http_client = network::init(
        peripherals.WIFI,
        TimerGroup::new(peripherals.TIMG0).timer0,
        peripherals.RADIO_CLK,
        Rng::new(peripherals.RNG),
        client_config,
        spawner,
    )
    .await
    .unwrap();

    info!("Network initialized");

    // Step 5: Init tagdb
    let (tag_db, updater) = tagdb::init();

    // Step 6: Spawn updater
    spawner.must_spawn(web::updater(http_client, updater));

    // Step 7: Init UART
    let config = esp_hal::uart::Config::default()
        .with_rx(RxConfig::default().with_fifo_full_threshold(UART_READ_BUF_SIZE as u16));

    let (tx_pin, rx_pin) = (peripherals.GPIO6, peripherals.GPIO7);
    let uart0 = Uart::new(peripherals.UART1, config)
        .unwrap()
        .with_tx(tx_pin)
        .with_rx(rx_pin)
        .into_async();
    // add buffering so that we definitely won't overflow the hardware RX buffer
    let uart0 = with_buffer(uart0, &spawner);

    // Step 8: run OEPL handler
    run_oepl_protocol(uart0, &tag_db).await.unwrap();
}
