//! Save as examples/aula_caps.rs in aula-probe. Run: cargo run --example aula_caps
//! One attached snapshot. No input reports, output reports or configuration commands.
//! Collection labels are diagnostic hints only. Re-enumerate on every reconnect.

#[cfg(not(windows))]
fn main() {
    eprintln!("Run this diagnostic on Windows with the wired AULA attached.");
    std::process::exit(2);
}

#[cfg(windows)]
fn main() {
    if let Err(message) = win::run() {
        eprintln!("{message}");
        std::process::exit(1);
    }
}

// Display a short label only when Windows includes it in the hardware segment.
// Never select an endpoint by parsing a path. Never log the instance segment.
#[cfg(any(windows, test))]
fn label(path: &str) -> String {
    path.split('#')
        .nth(1)
        .unwrap_or_default()
        .split('&')
        .map(str::to_ascii_uppercase)
        .find(|s| {
            s.len() == 5 && s.starts_with("COL") && s[3..].bytes().all(|b| b.is_ascii_hexdigit())
        })
        .unwrap_or_else(|| "UNKNOWN".to_owned())
}

#[cfg(windows)]
mod win {
    use hidapi::HidApi;
    use std::collections::BTreeSet;
    use std::ffi::c_void;
    use std::fs::OpenOptions;
    use std::os::windows::fs::OpenOptionsExt;
    use std::os::windows::io::AsRawHandle;
    use std::ptr;
    use std::thread::sleep;
    use std::time::Duration;

    // Windows SDK hidpi.h, HIDP_CAPS. The last 10 USHORT counters are unused.
    // https://learn.microsoft.com/windows-hardware/drivers/ddi/hidpi/ns-hidpi-_hidp_caps
    #[repr(C)]
    #[derive(Default)]
    struct Caps {
        usage: u16,
        page: u16,
        input: u16,
        output: u16,
        feature: u16,
        _reserved: [u16; 17],
        _counts: [u16; 10],
    }

    const _: () = assert!(std::mem::size_of::<Caps>() == 64);

    #[link(name = "hid")]
    unsafe extern "system" {
        fn HidD_GetPreparsedData(handle: *mut c_void, data: *mut *mut c_void) -> u8;
        fn HidP_GetCaps(data: *mut c_void, caps: *mut Caps) -> i32;
        fn HidD_FreePreparsedData(data: *mut c_void) -> u8;
    }

    fn inspect(path: &str) -> Result<Caps, String> {
        // Desired access zero requests metadata only. File owns the handle.
        let handle = OpenOptions::new()
            .access_mode(0)
            .open(path)
            .map_err(|e| format!("open error {:?}", e.raw_os_error()))?;
        let mut data = ptr::null_mut();
        let mut caps = Caps::default();
        // SAFETY: live file handle and valid output pointer. Only a successful
        // allocation is passed to the parser, then released once before return.
        let (status, freed) = unsafe {
            if HidD_GetPreparsedData(handle.as_raw_handle(), &mut data) == 0 || data.is_null() {
                return Err("HidD_GetPreparsedData failed".into());
            }
            let status = HidP_GetCaps(data, &mut caps);
            (status, HidD_FreePreparsedData(data))
        };
        if freed == 0 {
            return Err("HidD_FreePreparsedData failed".into());
        }
        if status != 0x0011_0000 {
            return Err(format!("HidP_GetCaps status 0x{status:08X}"));
        }
        if caps.page != 0xff00 || caps.usage != 1 {
            return Err("Capabilities changed. Repeat enumeration.".into());
        }
        Ok(caps)
    }

    pub(super) fn run() -> Result<(), &'static str> {
        let mut api = HidApi::new().map_err(|_| "HID initialization failed")?;
        println!("AULA 258A:010C | IFACE=1 | FF00:0001 | metadata only");
        let mut paths = BTreeSet::new();
        // Three paths are expected on the user's observed unit only.
        for attempt in 1..=7 {
            api.refresh_devices().map_err(|_| "HID refresh failed")?;
            paths.clear();
            for d in api.device_list().filter(|d| {
                d.vendor_id() == 0x258a
                    && d.product_id() == 0x010c
                    && d.interface_number() == 1
                    && d.usage_page() == 0xff00
                    && d.usage() == 1
            }) {
                let p = d.path().to_str().map_err(|_| "Invalid HID path encoding")?;
                if p.is_empty() {
                    return Err("Empty HID path");
                }
                paths.insert(p.to_owned());
            }
            println!("Scan {attempt}: {} distinct vendor paths", paths.len());
            if paths.len() >= 3 || attempt == 7 {
                break;
            }
            sleep(Duration::from_millis(750));
        }
        if paths.len() > 3 {
            return Err("Extra matches. Connect only one target board and retry.");
        }
        let mut labels = BTreeSet::new();
        let mut complete = paths.len() == 3;
        println!("COLLECTION  PAGE  USAGE  INPUT  OUTPUT  FEATURE  (max bytes)");
        for path in paths {
            let id = super::label(&path);
            if id == "UNKNOWN" || !labels.insert(id.clone()) {
                complete = false;
            }
            match inspect(&path) {
                Ok(c) => println!(
                    "{id:<10}  {:04X}  {:04X}   {:>5}  {:>6}  {:>7}",
                    c.page, c.usage, c.input, c.output, c.feature
                ),
                Err(e) => {
                    complete = false;
                    println!("{id:<10}  ERROR {e}");
                }
            }
        }
        if !complete {
            return Err("Incomplete or ambiguous snapshot. Keep K1 blocked.");
        }
        println!("Metadata collected. Configuration access and RGB remain unverified.");
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::label;

    #[test]
    fn distinguishes_all_three_collections() {
        for n in ["03", "05", "06"] {
            let path = format!(r"\\?\hid#vid_258a&pid_010c&mi_01&col{n}#private#guid");
            assert_eq!(label(&path), format!("COL{n}"));
        }
    }

    #[test]
    fn ignores_instance_data_and_missing_labels() {
        assert_eq!(label("hid#MI_00#serial&COL06#guid"), "UNKNOWN");
        assert_eq!(label(""), "UNKNOWN");
    }

    #[test]
    fn rejects_partial_labels() {
        for path in ["hid#MI_01&COL0#", "hid#COLZZ#", "hid#COL060#"] {
            assert_eq!(label(path), "UNKNOWN");
        }
    }
}
