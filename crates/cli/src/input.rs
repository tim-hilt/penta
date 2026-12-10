//! Reading what a command line says: text from stdin or inline, and the
//! values of the field flags `new` and `edit` share.

use std::io::Read;

use penta_base::json::Value;
use penta_tasks::Due;

use crate::Failure;

pub(crate) fn usage(message: impl Into<String>) -> Failure {
    Failure::Usage(message.into())
}

/// The text a flag reads: stdin for `-`, else `source` itself.
pub(crate) fn read(source: &str, stdin: &mut dyn Read) -> Result<String, Failure> {
    if source != "-" {
        return Ok(source.to_owned());
    }
    let mut text = String::new();
    stdin.read_to_string(&mut text)?;
    Ok(text)
}

/// `--priority`: 1 to 4.
pub(crate) fn priority(text: &str) -> Result<u8, Failure> {
    text.parse::<u8>()
        .ok()
        .filter(|p| (1..=4).contains(p))
        .ok_or_else(|| usage(format!("--priority takes 1 to 4, not {text}")))
}

/// `--due`: `YYYY-MM-DD` with an optional `THH:MM+HH:MM`.
pub(crate) fn due(text: &str) -> Result<Due, Failure> {
    Due::parse(text)
        .ok_or_else(|| usage(format!("--due takes YYYY-MM-DD[THH:MM+HH:MM], not {text}")))
}

/// The strings of a JSON array; `None` if it is anything else.
pub(crate) fn strings(value: &Value) -> Option<Vec<String>> {
    (value.as_array()?.iter())
        .map(|v| v.as_str().map(str::to_owned))
        .collect()
}
