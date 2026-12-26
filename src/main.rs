fn main() {
    if let Err(err) = meteon_lib::run().run_desktop() {
        eprintln!("Meteon failed to start: {err}");
        std::process::exit(1);
    }
}
