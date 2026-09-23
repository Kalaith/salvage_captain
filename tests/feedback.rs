use salvage_captain::game::feedback::Feedback;

#[test]
fn successful_notices_expire_regardless_of_wording() {
    for message in [
        "No damage remains.",
        "Tap RETURN WITH HAUL.",
        "Repair complete.",
    ] {
        let mut feedback = Feedback::default();
        feedback.notice(message);
        feedback.update(3.0, false);
        assert_eq!(feedback.message(), message);
        feedback.update(1.0, false);
        assert!(feedback.message().is_empty());
    }
}

#[test]
fn errors_remain_even_without_error_keywords() {
    let mut feedback = Feedback::default();
    feedback.error("Hold is full.");
    feedback.update(60.0, false);
    assert_eq!(feedback.message(), "Hold is full.");
}

#[test]
fn pause_preserves_the_remaining_reading_time() {
    let mut feedback = Feedback::default();
    feedback.notice("Fuel purchased.");
    feedback.update(2.0, false);
    feedback.update(60.0, true);
    assert_eq!(feedback.message(), "Fuel purchased.");
    feedback.update(2.0, false);
    assert!(feedback.message().is_empty());
}

#[test]
fn retry_replaces_a_blocker_with_a_timed_result() {
    let mut feedback = Feedback::default();
    feedback.error("Hold is full.");
    feedback.notice("Cargo moved.");
    feedback.update(4.0, false);
    assert!(feedback.message().is_empty());
    feedback.notice("Cargo moved.");
    feedback.error("Hold is full.");
    feedback.update(4.0, false);
    assert_eq!(feedback.message(), "Hold is full.");
}

#[test]
fn leaving_a_phase_clears_both_feedback_kinds() {
    let mut feedback = Feedback::default();
    feedback.error("Hold is full.");
    feedback.clear();
    assert!(feedback.message().is_empty());
    feedback.notice("Cargo moved.");
    feedback.clear();
    feedback.update(1.0, false);
    assert!(feedback.message().is_empty());
}
