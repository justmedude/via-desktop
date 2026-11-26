use hidapi::{HidApi, HidDevice};
use serde::Serialize;
use std::{
    collections::HashMap,
    time::{Duration, Instant},
};
#[derive(Clone, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Device {
    pub path: String,
    pub vendor_id: u16,
    pub product_id: u16,
    pub product_name: String,
}
pub struct Transport {
    api: HidApi,
    handles: HashMap<String, HidDevice>,
}
fn via_device(d: &hidapi::DeviceInfo) -> bool {
    d.usage_page() == 0xff60 && d.usage() == 0x61
}
impl Transport {
    pub fn new() -> Result<Self, String> {
        Ok(Self {
            api: HidApi::new().map_err(|e| e.to_string())?,
            handles: HashMap::new(),
        })
    }
    pub fn list(&mut self) -> Result<Vec<Device>, String> {
        self.api.refresh_devices().map_err(|e| e.to_string())?;
        let devices: Vec<_> = self
            .api
            .device_list()
            .filter(|d| via_device(d))
            .map(|d| Device {
                path: d.path().to_string_lossy().into_owned(),
                vendor_id: d.vendor_id(),
                product_id: d.product_id(),
                product_name: d.product_string().unwrap_or("VIA keyboard").into(),
            })
            .collect();
        self.handles
            .retain(|path, _| devices.iter().any(|d| d.path == *path));
        Ok(devices)
    }
    pub fn open(&mut self, path: &str) -> Result<(), String> {
        if self.handles.contains_key(path) {
            return Ok(());
        }
        self.api.refresh_devices().map_err(|e| e.to_string())?;
        let info = self
            .api
            .device_list()
            .find(|d| via_device(d) && d.path().to_bytes() == path.as_bytes())
            .ok_or("VIA interface disconnected or not authorized")?;
        let device = info.open_device(&self.api).map_err(|e| e.to_string())?;
        self.handles.insert(path.into(), device);
        Ok(())
    }
    pub fn close(&mut self, path: &str) {
        self.handles.remove(path);
    }
    pub fn exchange(&mut self, path: &str, data: &[u8]) -> Result<Vec<Vec<u8>>, String> {
        if data.len() != 32 {
            return Err("VIA reports must contain exactly 32 bytes".into());
        }
        self.open(path)?;
        let result = (|| {
            let dev = self.handles.get(path).unwrap();
            let mut report = [0u8; 33];
            report[1..].copy_from_slice(data);
            let written = dev.write(&report).map_err(|e| e.to_string())?;
            if written != report.len() {
                return Err(format!("Short HID write: {written}"));
            }
            let start = Instant::now();
            let mut reports = Vec::new();
            while start.elapsed() < Duration::from_millis(1500) {
                let mut buffer = [0u8; 64];
                let count = dev
                    .read_timeout(&mut buffer, 100)
                    .map_err(|e| e.to_string())?;
                if count == 0 {
                    continue;
                }
                let message = buffer[..count].to_vec();
                let reply = message[0] == data[0] || message[0] == 0xff;
                reports.push(message);
                if reply {
                    return Ok(reports);
                }
                if reports.len() > 32 {
                    return Err("Too many unsolicited reports".into());
                }
            }
            Err("Keyboard response timed out; reconnect the keyboard and retry".into())
        })();
        if result.is_err() {
            self.close(path)
        }
        result
    }
}
pub fn probe() -> Result<serde_json::Value, String> {
    let mut io = Transport::new()?;
    let devices = io.list()?;
    let mut results = Vec::new();
    for d in devices {
        let mut request = [0u8; 32];
        request[0] = 1;
        let protocol = io.exchange(&d.path, &request)?;
        request[0] = 0x11;
        let layers = io.exchange(&d.path, &request)?;
        request = [0u8; 32];
        request[0] = 0x12;
        request[3] = 28;
        let keys = io.exchange(&d.path, &request)?;
        results.push(
            serde_json::json!({"device":d,"protocol":protocol,"layers":layers,"keymapRead":keys}),
        );
    }
    Ok(serde_json::json!(results))
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn rejects_invalid_report_sizes() {
        let mut t = Transport::new().unwrap();
        assert!(t
            .exchange("not-a-device", &[1])
            .unwrap_err()
            .contains("32 bytes"));
    }
}
