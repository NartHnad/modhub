use std::collections::{BTreeMap, BTreeSet};

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]

/*
A Identified Composite Key for a HID device
It consists of the following fields:
- vid: u16 - Vendor ID of the device
- pid: u16 - Product ID of the device
- page: u16 - Usage Page of the device
- usage: u16 - Usage of the device
- interface: i32 - Interface number of the device, -1 if unknown
*/
pub struct Key {
    pub vid: u16,
    pub pid: u16,
    pub page: u16,
    pub usage: u16,
    pub interface: i32,
}

impl Key {
    /*
    Returns a string representation of the key in the format "VID:PID:PAGE:USAGE:IFACE".
    */
    pub fn selector(self) -> String {
        format!(
            "{:04X}:{:04X}:{:04X}:{:04X}:{}",
            self.vid, self.pid, self.page, self.usage, self.interface
        )
    }

    /*
    Returns true if the usage page is in the vendor-defined range (0xff00 and above).
    */
    pub fn vendor_defined(self) -> bool {
        self.page >= 0xff00
    }
}

/*
A collection of identified composite keys for HID devices.
*/
pub type Inventory = BTreeMap<Key, usize>;

/*
Creates an inventory of HID devices from an iterable collection of keys.
- keys: An iterable collection of Key items.
Returns: Inventory - A BTreeMap where each key is a Key and the value is the count of occurrences of that key.
*/
pub fn inventory(keys: impl IntoIterator<Item = Key>) -> Inventory {
    let mut result = Inventory::new();
    for key in keys {
        *result.entry(key).or_default() += 1;
    }
    result
}

/*
Function to identify new additions in the inventory of HID devices.
- before: &Inventory - A reference to the inventory before the scan.
- after: &Inventory - A reference to the inventory after the scan.
Returns: BTreeSet<Key> - A set of keys that are present in 'after' but not in 'before', and have a count of 1 in 'after'.
*/
pub fn additions(before: &Inventory, after: &Inventory) -> BTreeSet<Key> {
    after
        .iter() // Iterate over the key-value pairs in the 'after' inventory
        .filter_map(|(k, n)| {
            (*n == 1 && !before.contains_key(k)) // Filter for keys that are unique in 'after' and not present in 'before'
                .then_some(*k) // Return the key if it meets the criteria
        })
        .collect() // Encapsulate to a BTreeSet
}

/*
Fuunction to determine if a given key is eligible based on the provided inventories and a desired selector.
- key: Key - The key to check for eligibility.
- before: &Inventory - A reference to the inventory before the scan.
- current: &Inventory - A reference to the inventory after the scan.
- wanted: &str - The desired selector string to match against the key's selector.
Returns: bool - True if the key is eligible, false otherwise.
*/
pub fn eligible(key: Key, before: &Inventory, current: &Inventory, wanted: &str) -> bool {
    key.vendor_defined() // Ensure the key is vendor-defined
        && key.selector() == wanted
        && !before.contains_key(&key) // Ensure the key was not present in the 'before' inventory
        && current.get(&key) == Some(&1) // Ensure the key is present in the 'current' inventory with a count of 1
}

/*
Function to determine the stable set of keys across three cycles of inventories.
- cycles: &[BTreeSet<Key>] - A slice containing three sets of keys representing three cycles of inventories.
Returns: BTreeSet<Key> - A set of keys that are present in all three cycles, or an empty set if the number of cycles is not equal to three.
*/
pub fn stable(cycles: &[BTreeSet<Key>]) -> BTreeSet<Key> {
    if cycles.len() != 3 {
        return BTreeSet::new();
    }

    cycles[0]
        .iter()
        .copied()
        .filter(|k| cycles.iter().all(|round| round.contains(k)))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    const K: Key = Key {
        vid: 1,
        pid: 2,
        page: 0xff01,
        usage: 3,
        interface: -1,
    };

    #[test]
    fn keeps_unknown_interface_as_negative_one() {
        assert_eq!(K.selector(), "0001:0002:FF01:0003:-1");
    }

    #[test]
    fn excludes_existing_and_duplicate_tuples() {
        assert!(additions(&inventory([K]), &inventory([K])).is_empty());
        assert!(additions(&inventory([]), &inventory([K, K])).is_empty());
        assert!(!eligible(
            K,
            &inventory([K]),
            &inventory([K]),
            &K.selector()
        ));
        assert!(!eligible(
            K,
            &inventory([]),
            &inventory([K, K]),
            &K.selector()
        ));
    }

    #[test]
    fn never_selects_standard_keyboard_input() {
        let k = Key {
            page: 1,
            usage: 6,
            ..K
        };
        assert!(!eligible(k, &inventory([]), &inventory([k]), &k.selector()));
    }

    #[test]
    fn requires_exact_selection() {
        assert!(eligible(K, &inventory([]), &inventory([K]), &K.selector()));
        assert!(!eligible(K, &inventory([]), &inventory([K]), "wrong"));
    }

    #[test]
    fn requires_three_consistent_cycles() {
        let good = BTreeSet::from([K]);
        assert!(stable(&[good.clone(), good.clone()]).is_empty());
        assert!(stable(&[good.clone(), BTreeSet::new(), good.clone()]).is_empty());
        assert_eq!(stable(&[good.clone(), good.clone(), good.clone()]), good);
    }
}
