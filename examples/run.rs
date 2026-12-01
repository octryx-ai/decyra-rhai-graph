//! Fuehrt ein Rhai-Skript mit den Graph-Funktionen aus.
//! Aufruf: cargo run --example run -- examples/fraud_ring.rhai

fn main() {
    let path = std::env::args()
        .nth(1)
        .unwrap_or_else(|| "examples/fraud_ring.rhai".to_string());
    let mut engine = rhai::Engine::new();
    decyra_rhai_graph::register(&mut engine);
    match engine.eval_file::<rhai::Dynamic>(path.into()) {
        Ok(result) => println!("Ergebnis: {result}"),
        Err(e) => {
            eprintln!("Fehler: {e}");
            std::process::exit(1);
        }
    }
}
