//! The pictures surface (`interface/pictures.bind`). The rules live in
//! `penta_base::pictures`.

use penta_base::pictures;

pub fn header_length() -> u32 {
    pictures::HEADER as u32
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_header_is_what_the_rules_need() {
        assert_eq!(header_length() as usize, pictures::HEADER);
    }
}
