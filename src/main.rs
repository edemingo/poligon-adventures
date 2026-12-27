fn main() {
    if let Err(error) = icosaedro::jugar(None) {
        eprintln!("{error}");
        std::process::exit(1);
    }
}
