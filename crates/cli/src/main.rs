//! The standalone `penta`: a Device of its own, for machines without the app.

use std::io;
use std::process::ExitCode;

use penta_cli::{StandaloneHost, run};

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let host = StandaloneHost::from_environment();
    let code = run(
        &args,
        &mut io::stdin().lock(),
        &mut io::stdout().lock(),
        &mut io::stderr().lock(),
        &host,
    );
    ExitCode::from(code)
}
