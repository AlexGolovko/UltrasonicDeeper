//! Wi-Fi access point `sonar` and the websockets `/sonar`, `/raw` and `/logs`.

use std::ffi::{c_int, c_void};
use std::net::Ipv4Addr;
use std::sync::atomic::{AtomicPtr, Ordering};
use std::sync::{Arc, Mutex};
use std::time::Instant;

use esp_idf_hal::modem::Modem;
use esp_idf_svc::eventloop::EspSystemEventLoop;
use esp_idf_svc::handle::RawHandle;
use esp_idf_svc::http::server::ws::{EspHttpWsConnection, EspHttpWsDetachedSender};
use esp_idf_svc::http::server::{Configuration as HttpConfig, EspHttpServer};
use esp_idf_svc::ipv4::{Configuration as IpConfig, Mask, RouterConfiguration, Subnet};
use esp_idf_svc::netif::{EspNetif, NetifConfiguration, NetifStack};
use esp_idf_svc::nvs::EspDefaultNvsPartition;
use esp_idf_svc::sys::{self, EspError};
use esp_idf_svc::wifi::{
    AccessPointConfiguration, AuthMethod, BlockingWifi, Configuration, EspWifi, WifiDriver,
};
use esp_idf_svc::ws::FrameType;

const SSID: &str = "sonar";
const ADDRESS: Ipv4Addr = Ipv4Addr::new(192, 168, 4, 1);
const PORT: u16 = 5000;
/// 3 for `/sonar`, 1 for `/raw` (or `/samples` in the sampling test), 1 for `/logs`,
/// 1 so that a new `/logs` client can replace a vanished one.
const MAX_CONNECTIONS: usize = 6;
/// A client that takes longer than this to accept a frame is dropped.
const SEND_LIMIT_MS: i64 = 500;

/// Handle of the running web server, for `close`.
static SERVER: AtomicPtr<c_void> = AtomicPtr::new(std::ptr::null_mut());

#[cfg(feature = "sampling-test")]
static SAMPLES_CLIENT: Mutex<Option<EspHttpWsDetachedSender>> = Mutex::new(None);

type Clients = Arc<Mutex<Vec<EspHttpWsDetachedSender>>>;

pub struct Server {
    // The server stops when this is dropped.
    _http: EspHttpServer<'static>,
    readers: Clients,
    raw_readers: Clients,
    // Wi-Fi stops when this is dropped.
    _wifi: BlockingWifi<EspWifi<'static>>,
}

pub fn start(modem: Modem<'static>) -> Result<Server, EspError> {
    let wifi = start_wifi(modem)?;
    let mut http = EspHttpServer::new(&HttpConfig {
        http_port: PORT,
        max_open_sockets: MAX_CONNECTIONS,
        lru_purge_enable: false,
        ..Default::default()
    })
    .map_err(|e| e.0)?;
    SERVER.store(http.handle(), Ordering::Relaxed);

    let readers = add_channel(&mut http, "/sonar")?;
    let raw_readers = add_channel(&mut http, "/raw")?;
    http.ws_handler("/logs", None, |conn| {
        if conn.is_new() {
            crate::logs::set_reader(accept(conn, "/logs")?);
            // This client missed the start of the log.
            log::info!("sonar firmware {}", crate::VERSION);
        } else if conn.is_closed() {
            log::info!("/logs client {} left", conn.session());
        } else {
            ignore_message(conn)?;
        }
        Ok::<_, EspError>(())
    })?;

    #[cfg(feature = "sampling-test")]
    http.ws_handler("/samples", None, |conn| {
        if conn.is_new() {
            *SAMPLES_CLIENT.lock().unwrap() = Some(accept(conn, "/samples")?);
        } else if !conn.is_closed() {
            ignore_message(conn)?;
        }
        Ok::<_, EspError>(())
    })?;

    Ok(Server {
        _http: http,
        readers,
        raw_readers,
        _wifi: wifi,
    })
}

impl Server {
    /// Clients of `/sonar` and `/raw` together.
    pub fn client_count(&self) -> usize {
        self.readers.lock().unwrap().len() + self.raw_readers.lock().unwrap().len()
    }

    /// Sends one reading to every `/sonar` client.
    pub fn send(&self, reading: &str) {
        send_to_all(
            &self.readers,
            "/sonar",
            FrameType::Text(false),
            reading.as_bytes(),
        );
    }

    /// Sends all samples of one ping to every `/raw` client: 2 bytes each, lowest byte first.
    pub fn send_raw(&self, samples: &[u16]) {
        if self.raw_readers.lock().unwrap().is_empty() {
            return;
        }
        let bytes: Vec<u8> = samples.iter().flat_map(|s| s.to_le_bytes()).collect();
        send_to_all(&self.raw_readers, "/raw", FrameType::Binary(false), &bytes);
    }
}

/// Adds a websocket that only sends, and returns the list of its clients.
fn add_channel(http: &mut EspHttpServer<'static>, path: &'static str) -> Result<Clients, EspError> {
    let clients = Clients::default();
    let list = clients.clone();
    http.ws_handler(path, None, move |conn| {
        if conn.is_new() {
            list.lock().unwrap().push(accept(conn, path)?);
        } else if conn.is_closed() {
            log::info!("{path} client {} left", conn.session());
            let session = conn.session();
            list.lock().unwrap().retain(|c| c.session() != session);
        } else {
            ignore_message(conn)?;
        }
        Ok::<_, EspError>(())
    })?;
    Ok(clients)
}

fn send_to_all(clients: &Clients, path: &str, frame_type: FrameType, frame: &[u8]) {
    // Copy the list: the server thread needs it while we wait for that same thread to send.
    let clients = clients.lock().unwrap().clone();
    for mut client in clients {
        let start = Instant::now();
        if let Err(e) = client.send(frame_type, frame) {
            if !client.is_closed() {
                log::warn!("{path} client {} dropped: {e}", client.session());
                close(client.session());
            }
        } else if start.elapsed().as_millis() >= SEND_LIMIT_MS as u128 {
            // Perhaps only a part of the frame went out, which breaks all frames after it.
            log::warn!("{path} client {} dropped: too slow", client.session());
            close(client.session());
        }
    }
}

fn start_wifi(modem: Modem<'static>) -> Result<BlockingWifi<EspWifi<'static>>, EspError> {
    let events = EspSystemEventLoop::take()?;
    let driver = WifiDriver::new(modem, events.clone(), Some(EspDefaultNvsPartition::take()?))?;
    let network = EspNetif::new_with_conf(&NetifConfiguration {
        ip_configuration: Some(IpConfig::Router(RouterConfiguration {
            subnet: Subnet {
                gateway: ADDRESS,
                mask: Mask(24),
            },
            ..Default::default()
        })),
        ..NetifConfiguration::wifi_default_router()
    })?;
    let wifi = EspWifi::wrap_all(driver, EspNetif::new(NetifStack::Sta)?, network)?;
    let mut wifi = BlockingWifi::wrap(wifi, events)?;
    wifi.set_configuration(&Configuration::AccessPoint(AccessPointConfiguration {
        ssid: SSID.try_into().unwrap(),
        // build.rs checked the length.
        password: env!("WIFI_PASSWORD").try_into().unwrap(),
        auth_method: AuthMethod::WPA2Personal,
        max_connections: 4,
        ..Default::default()
    }))?;
    wifi.start()?;
    wifi.wait_netif_up()?;
    let address = wifi.wifi().ap_netif().get_ip_info()?.ip;
    log::info!("access point \"{SSID}\" ready, ws://{address}:{PORT}/sonar");
    Ok(wifi)
}

/// Prepares a new connection for sending.
fn accept(conn: &EspHttpWsConnection, path: &str) -> Result<EspHttpWsDetachedSender, EspError> {
    let limit = sys::timeval {
        tv_sec: 0,
        tv_usec: (SEND_LIMIT_MS * 1000) as _,
    };
    let result = unsafe {
        sys::lwip_setsockopt(
            conn.session(),
            sys::SOL_SOCKET as c_int,
            sys::SO_SNDTIMEO as c_int,
            (&raw const limit).cast(),
            size_of_val(&limit) as _,
        )
    };
    if result != 0 {
        log::warn!("no send limit for {path} client {}", conn.session());
    }
    log::info!("{path} client {} joined", conn.session());
    conn.create_detached_sender()
}

/// The float only sends. Whatever a client sends is read and thrown away.
fn ignore_message(conn: &mut EspHttpWsConnection) -> Result<(), EspError> {
    let mut message = [0; 256];
    let (_, length) = conn.recv(&mut [])?;
    if length > message.len() {
        log::warn!("client {} sent {length} bytes, dropped", conn.session());
        close(conn.session());
    } else if length > 0 {
        conn.recv(&mut message)?;
    }
    Ok(())
}

/// Closes a connection. The server then calls the handler of its path with `is_closed`.
pub fn close(session: c_int) {
    // An error means that it is closed already.
    unsafe { sys::httpd_sess_trigger_close(SERVER.load(Ordering::Relaxed), session) };
}

#[cfg(feature = "sampling-test")]
pub fn send_samples(block: &[u8]) {
    // Copy the client: the server thread needs the lock while we wait for that thread to send.
    let client = SAMPLES_CLIENT.lock().unwrap().clone();
    if let Some(mut client) = client.filter(|c| !c.is_closed()) {
        if let Err(e) = client.send(FrameType::Binary(false), block) {
            log::warn!("/samples block not sent: {e}");
            close(client.session());
        }
    }
}
