//! Building the JSON the state files hold, in the layout every saved Book and
//! Library already has: compact, members sorted by key (`penta_base::json`).

pub(crate) use penta_base::json::{number, object, parse_bytes as parse, string};
