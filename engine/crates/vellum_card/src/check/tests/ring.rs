//! Where "if you chose a creature other than [this] as your Ring-bearer" and "one of each of those
//! kinds of counters" may be said.

use super::checked;
use crate::ability::Ability;
use crate::check::Malformed;
use crate::effect::build::{draw, put_one_of_each_triggered_kind, this, you};
use crate::effect::{Condition, Players};
use crate::trigger::{Subject, Trigger};

const TEMPTED: Trigger = Trigger::ring_tempts(Players::You);
const ANYONE: Trigger = Trigger::ring_tempts(Players::EachPlayer);
const CHOSEN: Trigger = Trigger::chooses_ring_bearer(Players::You);
const TOGETHER: Trigger = Trigger::counters_put(None, Subject::This).batched();
const EACH: Trigger = Trigger::counters_put(None, Subject::This);

const fn other_bearer(trigger: &'static Trigger) -> Ability {
    Ability::triggered(trigger)
        .only_if(&Condition::ChoseOtherRingBearer)
        .effect(&const { draw(you(), 1) })
}

const fn those_kinds(trigger: &'static Trigger) -> Ability {
    Ability::triggered(trigger).effect(&const { put_one_of_each_triggered_kind(this()) })
}

#[test]
fn only_the_ring_tempting_you_says_whom_you_chose() {
    static YOU: [Ability; 1] = [other_bearer(&TEMPTED)];
    static ANY: [Ability; 1] = [other_bearer(&ANYONE)];
    static CHOOSES: [Ability; 1] = [other_bearer(&CHOSEN)];
    assert_eq!(checked(&YOU), Ok(()));
    assert_eq!(checked(&ANY), Err(Malformed::OtherRingBearer));
    assert_eq!(checked(&CHOOSES), Err(Malformed::OtherRingBearer));
}

#[test]
fn only_one_or_more_counters_put_together_have_kinds() {
    static BATCH: [Ability; 1] = [those_kinds(&TOGETHER)];
    static ONE: [Ability; 1] = [those_kinds(&EACH)];
    static ENTERS: [Ability; 1] = [those_kinds(&Trigger::ENTERS)];
    assert_eq!(checked(&BATCH), Ok(()));
    assert_eq!(checked(&ONE), Err(Malformed::TriggeredCounterKinds));
    assert_eq!(checked(&ENTERS), Err(Malformed::TriggeredCounterKinds));
}
