use std::fs::{self, File, OpenOptions};
use std::io::{Read, Write};
use std::os::unix::io::AsRawFd;
use std::path::{Path, PathBuf};

pub const VID: u16 = 0x0C45;
pub const PID: u16 = 0x80B1;
pub const REPORT_SIZE: usize = 64;
pub const HEADER_SIZE: usize = 8;
pub const CHUNK_SIZE: usize = REPORT_SIZE - HEADER_SIZE; // 56

#[derive(Debug)]
pub enum TransportError {
    DeviceNotFound,
    Io(std::io::Error),
    Timeout(u8),
}

impl std::fmt::Display for TransportError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::DeviceNotFound => write!(f, "AK820MAX (0c45:80b1, usage_page 0xFF68) not found in /dev/hidraw*"),
            Self::Io(e) => write!(f, "HID I/O error: {e}"),
            Self::Timeout(cmd) => write!(f, "Timeout waiting response for cmd 0x{cmd:02X}"),
        }
    }
}

impl std::error::Error for TransportError {}

impl From<std::io::Error> for TransportError {
    fn from(e: std::io::Error) -> Self {
        Self::Io(e)
    }
}

pub fn find_hidraw_path() -> Result<PathBuf, TransportError> {
    let mut entries: Vec<_> = fs::read_dir("/sys/class/hidraw")?
        .filter_map(|e| e.ok())
        .collect();
    entries.sort_by_key(|e| e.file_name());

    for entry in entries {
        let name = entry.file_name();
        let uevent_path = entry.path().join("device/uevent");
        let Ok(uevent) = fs::read_to_string(&uevent_path) else {
            continue;
        };
        let has_id = uevent.lines().any(|line| {
            line.strip_prefix("HID_ID=").is_some_and(|v| {
                v.eq_ignore_ascii_case("0003:00000C45:000080B1")
            })
        });
        if !has_id {
            continue;
        }
        let rdesc_path = entry.path().join("device/report_descriptor");
        let Ok(rdesc) = fs::read(&rdesc_path) else {
            continue;
        };
        // Vendor Usage Page 0xFF68 -> bytes [0x06, 0x68, 0xFF]
        if rdesc.windows(3).any(|w| w == [0x06, 0x68, 0xFF]) {
            return Ok(Path::new("/dev").join(name));
        }
    }
    Err(TransportError::DeviceNotFound)
}

pub struct HidRawTransport {
    file: File,
    pub path: PathBuf,
}

impl HidRawTransport {
    pub fn open_default() -> Result<Self, TransportError> {
        let path = find_hidraw_path()?;
        Self::open(&path)
    }

    pub fn open(path: &Path) -> Result<Self, TransportError> {
        let file = OpenOptions::new().read(true).write(true).open(path)?;
        let fd = file.as_raw_fd();
        unsafe {
            let flags = libc::fcntl(fd, libc::F_GETFL);
            if flags >= 0 {
                libc::fcntl(fd, libc::F_SETFL, flags | libc::O_NONBLOCK);
            }
        }
        Ok(Self {
            file,
            path: path.to_path_buf(),
        })
    }

    fn drain_input(&mut self) {
        let mut tmp = [0u8; 64];
        while self.file.read(&mut tmp).is_ok() {}
    }

    fn write_packet(&mut self, pkt: &[u8; REPORT_SIZE]) -> Result<(), TransportError> {
        let mut buf = [0u8; REPORT_SIZE + 1];
        buf[0] = 0x00; // Report ID 0
        buf[1..].copy_from_slice(pkt);
        self.file.write_all(&buf)?;
        Ok(())
    }

    fn read_response(
        &mut self,
        cmd: u8,
        expected_addr: Option<u16>,
        timeout_ms: i32,
    ) -> Result<[u8; REPORT_SIZE], TransportError> {
        let fd = self.file.as_raw_fd();
        let deadline = std::time::Instant::now()
            + std::time::Duration::from_millis(timeout_ms.max(1) as u64);
        let mut resp = [0u8; REPORT_SIZE];

        loop {
            let rem = deadline
                .saturating_duration_since(std::time::Instant::now())
                .as_millis() as i32;
            if rem <= 0 {
                return Err(TransportError::Timeout(cmd));
            }
            let mut pfd = libc::pollfd {
                fd,
                events: libc::POLLIN,
                revents: 0,
            };
            let rc = unsafe { libc::poll(&mut pfd, 1, rem.min(200)) };
            if rc <= 0 {
                continue;
            }
            match self.file.read(&mut resp) {
                Ok(n) if n >= HEADER_SIZE && resp[0] == 0x55 && resp[1] == cmd => {
                    if let Some(addr) = expected_addr {
                        let got_addr = u16::from_le_bytes([resp[3], resp[4]]);
                        if got_addr != addr {
                            continue;
                        }
                    }
                    return Ok(resp);
                }
                Ok(_) => continue,
                Err(e) if e.kind() == std::io::ErrorKind::WouldBlock => continue,
                Err(e) => return Err(TransportError::Io(e)),
            }
        }
    }

    pub fn send_raw_no_reply(&mut self, pkt: &[u8; REPORT_SIZE]) -> Result<(), TransportError> {
        self.write_packet(pkt)
    }

    pub fn send_compiled_packet(
        &mut self,
        cmd: u8,
        check_addr: bool,
        pkt: &[u8; REPORT_SIZE],
        timeout_ms: i32,
    ) -> Result<(), TransportError> {
        let addr = u16::from_le_bytes([pkt[3], pkt[4]]);
        for attempt in 0..=2 {
            self.drain_input();
            self.write_packet(pkt)?;
            let exp = if check_addr { Some(addr) } else { None };
            match self.read_response(cmd, exp, timeout_ms) {
                Ok(_) => return Ok(()),
                Err(TransportError::Timeout(_)) if attempt < 2 => continue,
                Err(e) => return Err(e),
            }
        }
        Err(TransportError::Timeout(cmd))
    }

    pub fn nx_transfer(
        &mut self,
        cmd: u8,
        content_size: usize,
        addr_start: u16,
        data: Option<&[u8]>,
        last_packet_flag: bool,
        check_addr: bool,
        timeout_ms: i32,
        max_retries: usize,
    ) -> Result<Vec<u8>, TransportError> {
        let n_pkts = content_size.div_ceil(CHUNK_SIZE).max(1);
        let mut out = Vec::with_capacity(content_size);

        for i in 0..n_pkts {
            let addr = addr_start.wrapping_add((i * CHUNK_SIZE) as u16);
            let rem = content_size.saturating_sub(i * CHUNK_SIZE);
            let len = if i == n_pkts - 1 { rem } else { CHUNK_SIZE };

            let mut pkt = [0u8; REPORT_SIZE];
            pkt[0] = 0xAA;
            pkt[1] = cmd;
            pkt[2] = len as u8;
            pkt[3] = (addr & 0xFF) as u8;
            pkt[4] = (addr >> 8) as u8;
            if last_packet_flag && i == n_pkts - 1 {
                pkt[6] = 1;
            }
            if let Some(src) = data {
                let start = i * CHUNK_SIZE;
                if start < src.len() {
                    let end = (start + CHUNK_SIZE).min(src.len());
                    let slice = &src[start..end];
                    pkt[HEADER_SIZE..HEADER_SIZE + slice.len()].copy_from_slice(slice);
                }
            }

            let mut attempt = 0;
            loop {
                self.drain_input();
                self.write_packet(&pkt)?;
                let exp_addr = if check_addr { Some(addr) } else { None };
                match self.read_response(cmd, exp_addr, timeout_ms) {
                    Ok(resp) => {
                        let take = len.min(REPORT_SIZE - HEADER_SIZE);
                        out.extend_from_slice(&resp[HEADER_SIZE..HEADER_SIZE + take]);
                        break;
                    }
                    Err(TransportError::Timeout(_)) if attempt < max_retries => {
                        attempt += 1;
                    }
                    Err(e) => return Err(e),
                }
            }
        }
        out.truncate(content_size);
        Ok(out)
    }

    pub fn nx_custom_header(
        &mut self,
        header: &[u8; 8],
        content_size: usize,
        timeout_ms: i32,
    ) -> Result<Vec<u8>, TransportError> {
        let mut pkt = [0u8; REPORT_SIZE];
        pkt[..8].copy_from_slice(header);
        self.drain_input();
        self.write_packet(&pkt)?;
        let resp = self.read_response(header[1], None, timeout_ms)?;
        let take = content_size.min(REPORT_SIZE - HEADER_SIZE);
        Ok(resp[HEADER_SIZE..HEADER_SIZE + take].to_vec())
    }
}

pub fn crc16_ccitt(data: &[u8]) -> u16 {
    let mut crc: u16 = 0xFFFF;
    for &b in data {
        crc ^= (b as u16) << 8;
        for _ in 0..8 {
            if (crc & 0x8000) != 0 {
                crc = (crc << 1) ^ 0x1021;
            } else {
                crc <<= 1;
            }
        }
    }
    crc
}

