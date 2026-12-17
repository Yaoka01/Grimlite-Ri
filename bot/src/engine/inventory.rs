//! Automatic bank/bag management decisions (`CmdAutoBank`).
//!
//! Pure planning logic, separated from the Flash calls so it can be tested
//! offline: given the bag contents, the keep-list for the upcoming phase,
//! and the bag capacity, decide which items may be moved to the bank to make
//! room. Equipped items, keep-list items, and AC-tagged items are never
//! banked automatically.

use crate::state::SimpleItem;

/// Items that may be moved to the bank to free `needed` bag slots, in bag
/// order. Returns fewer than `needed` when not enough safe candidates exist.
pub fn plan_bank_cleanup(
    inventory: &[SimpleItem],
    keep: &[String],
    needed: usize,
) -> Vec<String> {
    if needed == 0 {
        return Vec::new();
    }
    let mut out = Vec::new();
    for item in inventory {
        if out.len() >= needed {
            break;
        }
        if item.equipped || item.is_ac {
            continue;
        }
        if keep.iter().any(|k| k.eq_ignore_ascii_case(&item.name)) {
            continue;
        }
        if !out.iter().any(|n: &String| n.eq_ignore_ascii_case(&item.name)) {
            out.push(item.name.clone());
        }
    }
    out
}

/// How many bag slots must be freed before pulling `pull_count` items from
/// the bank. `capacity <= 0` means unknown: never clean up blindly.
pub fn slots_to_free(inventory_len: usize, capacity: i32, pull_count: usize) -> usize {
    if capacity <= 0 {
        return 0;
    }
    let capacity = capacity as usize;
    (inventory_len + pull_count).saturating_sub(capacity)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn item(name: &str, equipped: bool, is_ac: bool) -> SimpleItem {
        SimpleItem {
            id: 1,
            char_item_id: 1,
            name: name.to_string(),
            qty: 1,
            category: "Misc".to_string(),
            is_ac,
            equipped,
            enh_level: 0,
            enh_name: String::new(),
        }
    }

    #[test]
    fn cleanup_never_banks_keep_equipped_or_ac() {
        let inv = vec![
            item("Void Highlord", false, true),
            item("Scarlet Sorceress", true, false),
            item("Exalted Apotheosis", false, false),
            item("Junk Item", false, false),
            item("Old Cape", false, false),
        ];
        let keep = vec!["Exalted Apotheosis".to_string()];
        assert_eq!(
            plan_bank_cleanup(&inv, &keep, 2),
            vec!["Junk Item".to_string(), "Old Cape".to_string()]
        );
        assert!(plan_bank_cleanup(&inv, &keep, 0).is_empty());
    }

    #[test]
    fn slots_to_free_only_when_capacity_known() {
        assert_eq!(slots_to_free(58, 60, 5), 3);
        assert_eq!(slots_to_free(10, 60, 5), 0);
        assert_eq!(slots_to_free(58, 0, 5), 0);
    }
}
