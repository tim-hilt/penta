//! The Item ID functions (`interface/item_id.bind`), see [`penta_base::item_id`], mirroring
//! `crates/bindings/src/item_id.rs`. What they give back, the bindings own as text.

use penta_base::item_id::{self, ItemId};
use penta_base::random::Entropy;

pub fn new() -> String {
    ItemId::new(&mut Entropy::from_system()).to_string()
}

pub fn claim(oldest_first: Vec<Option<&str>>) -> Vec<Option<String>> {
    let held: Vec<&str> = oldest_first.iter().map(|id| id.unwrap_or("")).collect();
    (item_id::claim(&held).into_iter())
        .map(|id| id.map(|id| id.to_string()))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_duplicate_or_missing_item_id_is_claimed_anew() {
        let first = new();
        let claimed = claim(vec![Some(&first), Some(&first), None]);
        assert_eq!(claimed[0], None);
        assert!(claimed[1].is_some() && claimed[2].is_some());
    }
}
