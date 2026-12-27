//! Run 05: independent, board-specific example. Use as examples/aula_reconnect.rs.
//! No device report transfers. Only --check-open also attempts hidapi open/close.
//! Collection labels are diagnostic hints. Compare all three observed profiles.

#[cfg(any(windows, test))]
fn candidate(rows: &[(u16, u16, u16)]) -> Option<usize> {
    let mut sorted = rows.to_vec();
    sorted.sort_unstable();
    if sorted != [(0, 0, 6), (4, 0, 0), (8, 0, 520)] {
        return None;
    }
    rows.iter().position(|&row| row == (8, 0, 520))
}

#[cfg(not(windows))]
fn main() {
    eprintln!("Run this diagnostic on Windows with the AULA initially disconnected.");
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

    fn prompt(message: &str) -> Result<(), String> {
        println!("{message} Wait for Windows, then press Enter on the laptop.");
        let mut line = String::new();
        match std::io::stdin().read_line(&mut line) {
            Ok(0) | Err(_) => Err("Interactive input required.".into()),
            Ok(_) => Ok(()),
        }
    }

    fn snapshot(api: &mut HidApi, attached: bool) -> Result<BTreeSet<String>, String> {
        let mut last = None;
        for index in 1..=12 {
            api.refresh_devices().map_err(|_| "HID refresh failed")?;
            let mut count = 0;
            let mut paths = BTreeSet::new();
            for d in api
                .device_list()
                .filter(|d| d.vendor_id() == 0x258a && d.product_id() == 0x010c)
            {
                count += 1;
                if d.interface_number() == 1 && d.usage_page() == 0xff00 && d.usage() == 1 {
                    let p = d.path().to_str().map_err(|_| "Invalid path encoding")?;
                    if p.is_empty() {
                        return Err("Missing HID path.".into());
                    }
                    paths.insert(p.to_owned());
                }
            }
            println!(
                "  Scan {index}: target records={count}, distinct vendor paths={}",
                paths.len()
            );
            if paths.len() > 3 {
                return Err(
                    "Unexpected extra paths. Check that only one target is attached.".into(),
                );
            }
            let ready = if attached {
                paths.len() == 3
            } else {
                count == 0
            };
            if ready && last.as_ref() == Some(&paths) {
                return Ok(paths);
            }
            last = ready.then_some(paths);
            if index < 12 {
                sleep(Duration::from_millis(500));
            }
        }
        Err("Stable attach/detach state missing. Keep the log and retry as a new run.".into())
    }

    fn check_attached(api: &mut HidApi, open: bool) -> Result<(), String> {
        let paths = snapshot(api, true)?;
        let mut profiles = Vec::new();
        for p in &paths {
            let c = inspect(p)?;
            let name = super::label(p);
            println!(
                "  {name} input={} output={} feature={}",
                c.input, c.output, c.feature
            );
            profiles.push((c.input, c.output, c.feature));
        }
        let Some(i) = super::candidate(&profiles) else {
            return Err("Run 04 profile changed or ambiguous. No access check attempted.".into());
        };
        let path = paths.iter().nth(i).ok_or("Missing candidate")?;
        println!("  Unique 8/0/520 candidate: {}", super::label(path));
        if open {
            let local = std::ffi::CString::new(path.as_str()).map_err(|_| "Invalid path")?;
            let handle = api
                .open_path(local.as_c_str())
                .map_err(|_| "hidapi open failed")?;
            drop(handle);
            println!("  hidapi open/close OK. No report sent.");
        }
        Ok(())
    }

    pub(super) fn run() -> Result<(), String> {
        let args: Vec<_> = std::env::args().skip(1).collect();
        let open = match args.as_slice() {
            [] => false,
            [flag] if flag == "--check-open" => true,
            _ => return Err("Usage: cargo run --example aula_reconnect -- [--check-open]".into()),
        };
        let mut api = HidApi::new().map_err(|_| "HID initialization failed")?;
        println!("AULA 258A:010C | IFACE=1 | FF00:0001 | check-open={open}");
        println!("Use one physical board, the same data cable and no receiver.");
        for cycle in 1..=3 {
            println!("Cycle {cycle}/3");
            prompt("1. Leave the external keyboard DISCONNECTED.")?;
            snapshot(&mut api, false)?;
            prompt("2. CONNECT only the keyboard by USB in wired mode.")?;
            let outcome = check_attached(&mut api, open);
            if let Err(e) = &outcome {
                println!("  Incomplete: {e}");
            }
            prompt("3. UNPLUG the keyboard USB cable.")?;
            snapshot(&mut api, false)?;
            outcome?;
            println!("Cycle {cycle}/3 complete.");
        }
        if open {
            println!("3/3 matched and opened. Review K1. Write access and RGB unverified.");
        } else {
            println!("3/3 matched. Metadata only. No configuration access checked.");
        }
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::candidate;

    #[test]
    fn select_by_profile_regardless_of_row_order() {
        assert_eq!(candidate(&[(0, 0, 6), (8, 0, 520), (4, 0, 0)]), Some(1));
        assert_eq!(candidate(&[(8, 0, 520), (4, 0, 0), (0, 0, 6)]), Some(0));
    }

    #[test]
    fn reject_incomplete_or_extra_sets() {
        assert_eq!(candidate(&[(8, 0, 520)]), None);
        assert_eq!(
            candidate(&[(4, 0, 0), (0, 0, 6), (8, 0, 520), (1, 1, 1)]),
            None
        );
    }

    #[test]
    fn reject_duplicate_or_changed_profiles() {
        assert_eq!(candidate(&[(8, 0, 520), (8, 0, 520), (4, 0, 0)]), None);
        assert_eq!(candidate(&[(4, 0, 0), (0, 0, 6), (8, 0, 521)]), None);
        assert_eq!(candidate(&[(0, 0, 6), (4, 1, 0), (8, 0, 520)]), None);
    }
}
