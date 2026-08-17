#![allow(clippy::unwrap_used)]

fn main() {
    if let Err(error) = nonograms_app::run_app() {
        eprintln!("{error:?}");
        std::process::exit(1);
    }
}
