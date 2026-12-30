// Generated from the card store by `just card header`: notes go below the end marker.
//! Gatewatch Beacon {2}{W}
//! Artifact
//!
//! This artifact enters with three loyalty counters on it.
//! {T}: Add {W}.
//! Whenever a planeswalker you control enters, if this artifact has loyalty counters on it, you may
//! move a loyalty counter from this artifact onto that planeswalker.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::Subject;

/// "Whenever a planeswalker you control enters".
static PLANESWALKER_ENTERS: Trigger = Trigger::of(
    TriggerEvent::Enters,
    Subject::A(Filter::All(&[
        Filter::Types(Types::PLANESWALKER),
        Filter::Whose(&Players::You),
    ])),
);

/// "If this artifact has loyalty counters on it".
static HAS_LOYALTY: Condition = Condition::Compare(
    Amount::Counters(Objects::This, CounterKind::Loyalty),
    Comparison::AtLeast,
    Amount::Fixed(1),
);

pub static CARD: CardDef = Printed::GatewatchBeacon
    .abilities(&[
        Ability::replacing(&Replacement::enters_with_counters(
            CounterKind::Loyalty,
            &Amount::Fixed(3),
        )),
        Ability::tap_for_mana(ManaSet::one(ManaColor::White)),
        Ability::triggered(&PLANESWALKER_ENTERS)
            .only_if(&HAS_LOYALTY)
            .effect(&may(
                you(),
                &move_counter(CounterKind::Loyalty, this(), Objects::TriggeredOn),
            )),
    ])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::It)])])
    .card();
