//! "Whenever you tap one or more untapped creatures" ([`crate::TriggerEvent::Taps`], batched).

use super::*;
use crate::{Subject, Trigger};

/// Each creature's tap makes the ability trigger, so without "This ability triggers only once each
/// turn" it would trigger several times for one event (CR 603.2c).
#[test]
fn tapping_one_or_more_needs_a_limit_of_once_each_turn() {
    const TAPS: Trigger = Trigger::taps(Players::You, Subject::A(Filter::Any));
    const EACH: &[Ability] = &[Ability::triggered(&TAPS).effect(&draw(Players::You, 1))];
    const UNLIMITED: &[Ability] =
        &[Ability::triggered(&TAPS.batched()).effect(&draw(Players::You, 1))];
    const ONCE: &[Ability] = &[Ability::triggered(&TAPS.batched())
        .triggers_once_each_turn()
        .effect(&draw(Players::You, 1))];
    const NAMES_ONE: &[Ability] = &[Ability::triggered(&TAPS.batched())
        .triggers_once_each_turn()
        .effect(&destroy(Objects::TriggeredOn))];
    assert_eq!(checked(EACH), Ok(()));
    assert_eq!(checked(UNLIMITED), Err(Malformed::BatchedTaps));
    assert_eq!(checked(ONCE), Ok(()));
    assert_eq!(checked(NAMES_ONE), Err(Malformed::TriggeredOn));
}
