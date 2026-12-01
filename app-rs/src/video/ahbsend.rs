//! Export decoded `AHardwareBuffer` handles to the glibc guest.
//!
//! The guest names a socket (`run/husk/video-ahb.sock`) inside the rootfs. When
//! a decoded picture is available this module sends one text header on that
//! stream and then the AHB itself as a `SCM_RIGHTS` payload with
//! `AHardwareBuffer_sendHandleToUnixSocket`. The guest imports the resulting
//! dma-buf as an EGLImage, so the pixels never enter guest memory.
//!
//! Back-pressure is the guest's `ACK`: the decoded Image is held until the
//! guest has imported the handle, which is what keeps the codec from writing
//! into a buffer somebody is still sampling.

use core::ffi::c_int;
use std::io::{BufRead, BufReader, Write};
use std::os::unix::net::UnixStream;
use std::path::Path;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::Mutex;
use std::time::Duration;

use super::{Ahb, AhbDesc, ImageApi};

const ACK_TIMEOUT: Duration = Duration::from_millis(5000);

struct Client {
    stream: UnixStream,
    reader: BufReader<UnixStream>,
    seq: u64,
}

static CLIENT: Mutex<Option<Client>> = Mutex::new(None);
static CONNECT_FAIL_LOGGED: AtomicBool = AtomicBool::new(false);
static SENT: AtomicU64 = AtomicU64::new(0);
static FAILED: AtomicU64 = AtomicU64::new(0);

fn socket_path(files: &Path) -> Option<std::path::PathBuf> {
    if let Some(rootfs) = super::active_rootfs() {
        return Some(rootfs.join("run/husk/video-ahb.sock"));
    }
    match crate::guest_rootfs::resolve_path(files, "run/husk/video-ahb.sock") {
        Ok(path) => Some(path),
        Err(error) => {
            if !CONNECT_FAIL_LOGGED.swap(true, Ordering::Relaxed) {
                crate::log(&format!("video|ahbsend|no-rootfs|{error}"));
            }
            None
        }
    }
}

fn connect(files: &Path) -> Option<Client> {
    let path = socket_path(files)?;
    match UnixStream::connect(&path) {
        Ok(stream) => {
            let _ = stream.set_read_timeout(Some(ACK_TIMEOUT));
            let _ = stream.set_write_timeout(Some(ACK_TIMEOUT));
            let reader = BufReader::new(stream.try_clone().ok()?);
            crate::log(&format!("video|ahbsend|CONNECT|{}", path.display()));
            Some(Client {
                stream,
                reader,
                seq: 0,
            })
        }
        Err(error) => {
            if !CONNECT_FAIL_LOGGED.swap(true, Ordering::Relaxed) {
                crate::log(&format!(
                    "video|ahbsend|no-client|{}|{error}",
                    path.display()
                ));
            }
            None
        }
    }
}

unsafe fn send_one(
    client: &mut Client,
    api: &ImageApi,
    buffer: *mut Ahb,
    desc: &AhbDesc,
    pts_ns: i64,
) -> bool {
    client.seq += 1;
    let seq = client.seq;
    let header = format!(
        "FRAME seq={seq} pts={pts_ns} w={} h={} stride={} format={} layers={} usage={}\n",
        desc.width, desc.height, desc.stride, desc.format, desc.layers, desc.usage
    );
    if client.stream.write_all(header.as_bytes()).is_err() {
        crate::log(&format!("video|ahbsend|hdr|FAIL|seq={seq}"));
        return false;
    }
    crate::log(&format!(
        "video|ahbsend|hdr|seq={seq}|bytes={}",
        header.len()
    ));
    let rc: c_int =
        (api.ahb_send_to_socket)(buffer, std::os::fd::AsRawFd::as_raw_fd(&client.stream));
    if rc != 0 {
        crate::log(&format!("video|ahbsend|send-fd|FAIL|seq={seq}|rc={rc}"));
        return false;
    }
    let mut ack = String::new();
    match client.reader.read_line(&mut ack) {
        Ok(0) => false,
        Ok(_) => ack.trim_start().starts_with("ACK"),
        Err(_) => false,
    }
}

/// Send the handle to the guest when it is listening. Returns true when the
/// guest acknowledged the frame.
pub(super) unsafe fn export_if_enabled(
    files: &Path,
    api: &ImageApi,
    buffer: *mut Ahb,
    desc: &AhbDesc,
    pts_ns: i64,
) -> bool {
    let mut slot = match CLIENT.lock() {
        Ok(slot) => slot,
        Err(_) => return false,
    };
    if slot.is_none() {
        let Some(client) = connect(files) else {
            return false;
        };
        *slot = Some(client);
    }
    let Some(client) = slot.as_mut() else {
        return false;
    };
    if send_one(client, api, buffer, desc, pts_ns) {
        let seq = client.seq;
        let sent = SENT.fetch_add(1, Ordering::Relaxed) + 1;
        if sent <= 3 || sent % 30 == 0 {
            crate::log(&format!(
                "video|ahbsend|frame|n={sent}|seq={seq}|pts={pts_ns}|size={}x{}|stride={}",
                desc.width, desc.height, desc.stride
            ));
        }
        true
    } else {
        let failed = FAILED.fetch_add(1, Ordering::Relaxed) + 1;
        crate::log(&format!("video|ahbsend|drop|n={failed}|seq={}", client.seq));
        *slot = None;
        false
    }
}

pub(super) fn sent() -> u64 {
    SENT.load(Ordering::Relaxed)
}
