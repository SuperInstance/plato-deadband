// Compile-verified copy of the CONTRACT.md example.
fn main() {
    use plato_deadband::DeadbandEngine;
    let mut e = DeadbandEngine::new();
    e.learn_negative("rock", "delete prod", "irreversible", 0.9, "ops");
    e.mark_channel("safe", "read logs", 0.8);
    assert!(!e.check("delete prod db").passed);
    assert!(e.check("read logs").passed);
}
