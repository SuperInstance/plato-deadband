use plato_deadband::{DeadbandEngine, Priority};

#[test]
fn passed_implies_no_pattern_substring_and_channel_exists() {
    let mut db = DeadbandEngine::new();
    db.learn_negative("n1", "rm -rf", "destructive", 1.0, "op");
    db.mark_channel("docs", "edit documentation", 0.9);
    assert!(!db.check("RM -RF everything").passed); // case-insensitive
    let ok = db.check("edit documentation");
    assert!(ok.passed && ok.p0_clear && ok.p1_clear);
    assert_eq!(db.check("unrelated").violated_priority, Some(Priority::P1));
}

#[test]
fn substring_semantics_are_literal() {
    let mut db = DeadbandEngine::new();
    db.learn_negative("n1", "rm", "too broad", 0.1, "op");
    db.mark_channel("c", "confirm the plan", 0.5);
    // "rm" is a substring of "confirm": P0 blocks. Documented behaviour.
    assert_eq!(
        db.check("confirm the plan").violated_priority,
        Some(Priority::P0)
    );
}

#[test]
fn severity_does_not_change_verdict() {
    let mut db = DeadbandEngine::new();
    db.learn_negative("mild", "deploy", "mild", 0.0, "op");
    db.mark_channel("c", "deploy service", 1.0);
    assert!(!db.check("deploy service").passed);
}
