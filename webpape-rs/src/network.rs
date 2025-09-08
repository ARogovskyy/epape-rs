use defmt::{info, warn, Format};
use embassy_executor::Spawner;
use embassy_net::{
    dns::DnsSocket,
    tcp::client::{TcpClient, TcpClientState},
    Runner, StackResources,
};
use embassy_time::{Duration, Timer};
use esp_hal::{peripherals::RADIO_CLK, rng::Rng};
use esp_wifi::{
    wifi::{
        ClientConfiguration, Configuration, WifiController, WifiDevice, WifiError, WifiEvent,
        WifiState,
    },
    EspWifiController,
};
use static_cell::ConstStaticCell;

const NUM_SOCKETS: usize = 4;
/// This is for the TCP-layer rx and tx buffers
pub const NETWORK_BUFFER_SIZE: usize = 2048;
const NUM_TCP_CONNS: usize = 1;

#[derive(Format, Debug)]
pub enum NetworkError {
    WifiError(WifiError),
}

pub type HttpClient = reqwless::client::HttpClient<
    'static,
    TcpClient<'static, NUM_TCP_CONNS, NETWORK_BUFFER_SIZE, NETWORK_BUFFER_SIZE>,
    DnsSocket<'static>,
>;
type Tcs = TcpClientState<NUM_TCP_CONNS, NETWORK_BUFFER_SIZE, NETWORK_BUFFER_SIZE>;
type Tcl = TcpClient<'static, NUM_TCP_CONNS, NETWORK_BUFFER_SIZE, NETWORK_BUFFER_SIZE>;

static STACK_RESOURCES: ConstStaticCell<StackResources<NUM_SOCKETS>> =
    ConstStaticCell::new(StackResources::<NUM_SOCKETS>::new());

static TCP_CLIENT_STATE: ConstStaticCell<Tcs> = ConstStaticCell::new(Tcs::new());

pub async fn init(
    wifi_peripheral: impl esp_hal::peripheral::Peripheral<P = esp_hal::peripherals::WIFI> + 'static,
    timer: esp_hal::timer::timg::Timer,
    radio_clocks: impl esp_hal::peripheral::Peripheral<P = RADIO_CLK> + 'static,
    mut rng: Rng,
    client_config: ClientConfiguration,
    spawner: Spawner,
) -> Result<HttpClient, NetworkError> {
    let wifi_ctrl: &'static mut EspWifiController = mk_static!(
        EspWifiController<'static>,
        esp_wifi::init(timer, rng, radio_clocks).unwrap()
    );
    let (mut controller, interfaces) =
        esp_wifi::wifi::new(wifi_ctrl, wifi_peripheral).map_err(NetworkError::WifiError)?;

    let device = interfaces.sta;
    let sta_config = embassy_net::Config::dhcpv4(Default::default());

    let seed = (rng.random() as u64) << 32 | rng.random() as u64;

    // Init network stack with exactly one socket
    let (stack, runner) = embassy_net::new(
        device,
        sta_config,
        // The number here determines the maximal number of sockets
        // we technically only need two: the DNS socket and TCP socket
        // but let's reserve 4
        STACK_RESOURCES.take(),
        seed,
    );

    let client_config = Configuration::Client(client_config);
    controller.set_configuration(&client_config).unwrap();

    spawner.must_spawn(connection(controller));
    spawner.must_spawn(net_task(runner));

    // Layer 1, 2 done, now let's do TCP & HTTP
    let tcp_client_state: &'static Tcs = TCP_CLIENT_STATE.take();
    let tcp_client: &'static Tcl = mk_static!(Tcl, Tcl::new(stack, tcp_client_state));
    let dns: &'static DnsSocket<'static> = mk_static!(DnsSocket<'static>, DnsSocket::new(stack));
    let client = HttpClient::new(tcp_client, dns); // Types implementing embedded-nal-async

    Ok(client)
}

#[embassy_executor::task]
pub async fn connection(mut controller: WifiController<'static>) {
    info!("start connection task");

    while let Err(err) = controller.start_async().await {
        warn!("Could not start. Retrying soon... {:?}", err);
        Timer::after(Duration::from_millis(5000)).await
    }
    info!("Started wifi");

    loop {
        match esp_wifi::wifi::sta_state() {
            WifiState::StaConnected => {
                Timer::after(Duration::from_millis(5000)).await;
                controller
                    .wait_for_events(WifiEvent::StaDisconnected.into(), false)
                    .await;
                warn!("Wifi disconnected");
            }
            WifiState::StaDisconnected | WifiState::StaStarted => {
                if let Err(err) = controller.connect_async().await {
                    warn!("Could not connect. Retrying soon... {:?}", err);
                    Timer::after(Duration::from_millis(5000)).await
                } else {
                    info!("Connected to wifi");
                }
            }
            _ => {
                panic!("Invalid wifi state. This should not happen. Restart the ESP")
            }
        }
    }
}

#[embassy_executor::task]
pub async fn net_task(mut runner: Runner<'static, WifiDevice<'static>>) {
    runner.run().await
}
