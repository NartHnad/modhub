// Run with not windows
#[cfg(not(windows))]
fn main() {
    eprintln!("The physical probe requires Windows. Use cargo test --lib for logic tests.");
    std::process::exit(2); // Exit the program immediately with error code 2
}
/*
0: Success
1: General error
2: Error due to unsupported platform (in this case, non-Windows)
 */

// Run with windows
#[cfg(windows)]
fn main() {
    if let Err(message) = windows_probe::run() {
        eprintln!("Error: {message}");
        std::process::exit(1); // Exit the program immediately with error code 1
    }
}

#[cfg(windows)]
mod windows_probe {
    use aula_probe::{Inventory, Key, additions, eligible, inventory, stable};
    use hidapi::{DeviceInfo, HidApi};
    use std::io::{self, Write};

    /*
    Function to extract a unique key from a DeviceInfo object.

    d: &DeviceInfo: borrowed to read the device information without taking ownership (move).

    Returns: Key: a unique key to identify the device
    */
    fn key(d: &DeviceInfo) -> Key {
        Key {
            vid: d.vendor_id(),
            pid: d.product_id(),
            page: d.usage_page(),
            usage: d.usage(),
            interface: d.interface_number(),
        }
    }

    /*
    Function to scan for HID devices and return an inventory of eligible devices.

    api: &mut HidApi: mutable reference to the HID API instance,
    allowing it to refresh and access device information.

    prompt: &str: a string slice used to display a prompt message to the user.

    Returns: Result<Inventory, &'static str>: Ok(Inventory) if successful,
    or Err(&'static str) with an error message if an error occurs.
     */
    fn scan(api: &mut HidApi, prompt: &str) -> Result<Inventory, &'static str> {
        print!("{prompt} Wait for Windows to settle, then press Enter. ");
        io::stdout().flush().map_err(|_| "Console unavailable")?;

        // Wait for user input to proceed
        let mut input = String::new();
        if io::stdin()
            .read_line(&mut input)
            .map_err(|_| "Input error")?
            == 0
        {
            return Err("Interactive console required");
        }

        api.refresh_devices().map_err(|_| "HID refresh failed")?;
        Ok(inventory(api.device_list().map(key)))
    }

    pub fn run() -> Result<(), &'static str> {
        // Collect all command-line arguments and skip the first one (the executable path)
        // Store remaining in String vector
        let arguments: Vec<_> = std::env::args().skip(1).collect();

        // Determine the desired action based on command-line arguments
        let wanted = match arguments.as_slice() {
            // 1. No arguments provided: Default mode
            [] => None, // Not provided --> Discovery only

            // 2. Argument provided: Check mode with specified selector
            [flag, selector] if flag == "--check-open" => Some(selector.as_str()),

            // 3. Invalid usage: Return an error message
            _ => return Err("Usage: aula-probe [--check-open VID:PID:PAGE:USAGE:IFACE]"),
        };

        // Initialize the HID API and handle potential errors --> Can be changed when scan() is called (refresh_devices())
        // --> Must be mutable
        let mut api = HidApi::new().map_err(|_| "HID API initialization failed")?;

        // Scan for eligible devices and handle potential errors
        let mut rounds = Vec::new(); // A vector to store the eligible devices found in each scan round
        let mut opened = 0; // Counter of open devices (max 3)

        println!("K1 | Use the laptop keyboard for Enter. Keep other peripherals unchanged.");
        println!("Format: VID:PID:PAGE:USAGE:IFACE (hex except interface).");

        for cycle in 1..=3 {
            println!("\nCycle {cycle}/3");

            // Scan for changed devices
            // Scan the devices when not connected with the keyboard
            let before = scan(&mut api, "Disconnect the keyboard (cable and receiver).")?;

            // Scan the devices when connected with the keyboard
            let current = scan(&mut api, "Attach only the keyboard by USB in wired mode.")?;

            // Display the current inventory of HID devices, filtering for a specific VID and PID
            println!("\n===== AULA HID INVENTORY =====");
            for (k, count) in &current {
                if k.vid == 0x258A && k.pid == 0x010C {
                    println!(
                        "VID={:04X} PID={:04X} PAGE={:04X} \
                        USAGE={:04X} IFACE={} COUNT={}",
                        k.vid, k.pid, k.page, k.usage, k.interface, count
                    );
                }
            }
            println!("==============================\n");

            // Identify newly added devices by comparing the two scans
            // Filter out the devices that were present in the 'before' scan from the 'current' scan to get the newly added devices
            let mut added = additions(&before, &current);
            if added.is_empty() {
                println!("No unique new tuple. Check mode, data cable and duplicates.");
            }

            // If a specific selector is provided, filter the added devices to check for that selector
            for k in &added {
                let class = if k.vendor_defined() {
                    "vendor-defined"
                } else {
                    "other"
                };
                println!(" {} {class}", k.selector());
            }

            /*
            Attempt to open the device corresponding to the specified selector (if provided).

            */
            let mut open_ok = None;
            if let Some(target) = wanted {
                let item = api
                    .device_list()
                    .find(|d| eligible(key(d), &before, &current, target));

                match item {
                    Some(d) if !d.path().to_bytes().is_empty() => match api.open_path(d.path()) {
                        Ok(handle) => {
                            drop(handle);
                            open_ok = Some(key(d));
                            println!("Open/Close OK. RGB is still unverified.");
                        }
                        Err(_) => println!("Open failed. Record the blocker without raw path."),
                    },

                    _ => {
                        println!("Skipped: selector absent, ambiguous, ineligible or missing path.")
                    }
                }
            }

            let after = scan(&mut api, "Unplug the keyboard cable.")?;
            added.retain(|k| !after.contains_key(k)); // Remove any keys that are still present in the 'after' scan from the 'added' list, leaving only those that disappeared after unplugging.
            if let Some(k) = open_ok
                && added.contains(&k)
            {
                opened += 1;
            }

            println!(
                "Unique tuples that disappeared after unplugging: {}",
                added.len()
            );
            rounds.push(added);
        }

        // Summarize the results of all scan rounds
        let consistent = stable(&rounds); // Identify keys that consistently appeared across all rounds
        println!(
            "\nStable candidates across all three cycles: {}",
            consistent.len()
        );

        for k in &consistent {
            println!(" {}", k.selector());
        }

        if wanted.is_some() {
            println!("Selected tuple opened and disappeared in {opened}/3 cycles.");
        } else {
            println!("Discovery only. No explicit endpoint requested.");
        }
        println!("Review device indentity and function manually.");
        Ok(())
    }
}
