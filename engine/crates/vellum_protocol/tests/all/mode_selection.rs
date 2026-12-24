//! Which modes a chooser that holds every mode picked lets a press toggle.

use vellum_protocol::prompt::ModeSelection;

/// A chooser of three modes with those in `picked` picked, of which `remaining` can be.
fn range(remaining: u8, picked: [u8; 3]) -> ModeSelection {
    ModeSelection {
        remaining,
        repeat: false,
        picked: picked.to_vec(),
        options: Vec::new(),
        spree: None,
        shared: None,
        range: true,
        optional: false,
        budget: None,
    }
}

/// A caster who can pay escalate's cost once chooses two modes at most: the third is dimmed once
/// two are picked, and the picked ones can still be put back.
#[test]
fn a_mode_the_caster_cannot_pay_for_does_not_toggle() {
    let selection = range(2, [1, 0, 1]);
    assert_eq!(
        [0, 1, 2].map(|mode| selection.toggles(mode)),
        [true, false, true]
    );
    assert!(range(2, [1, 0, 0]).toggles(1));
}

/// "Choose up to one" lets another mode take the place of the one picked, which "one or more"
/// with a second mode too dear does not.
#[test]
fn only_a_choice_of_up_to_one_replaces_its_mode() {
    let escalated = range(1, [1, 0, 0]);
    let up_to_one = ModeSelection {
        optional: true,
        ..escalated.clone()
    };
    assert!(!escalated.toggles(1));
    assert!(up_to_one.toggles(1));
}
