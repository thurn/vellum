// Generated from the card store by `just card header`: notes go below the end marker.
//! Tunnel Tipster {1}{G}
//! Creature — Mole Scout, 1/1
//!
//! At the beginning of your end step, if a face-down creature entered the battlefield under your
//! control this turn, put a +1/+1 counter on this creature.
//! {T}: Add {G}.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "A face-down creature."
const FACE_DOWN_CREATURE: Filter = Filter::All(&[creature(), Filter::FaceDown]);

/// "If a face-down creature entered the battlefield under your control this turn."
const FACE_DOWN_CREATURE_ENTERED: Condition = Condition::Compare(
    Amount::Tally(
        Players::You,
        Tally::EnteredMatching(&FACE_DOWN_CREATURE),
        Span::ThisTurn,
    ),
    Comparison::AtLeast,
    Amount::Fixed(1),
);

pub static CARD: CardDef = Printed::TunnelTipster
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::End, you()))
            .only_if(&FACE_DOWN_CREATURE_ENTERED)
            .effect(&add_counters(this(), CounterKind::PlusOne, 1)),
        Ability::tap_for_mana(ManaSet::one(ManaColor::Green)),
    ])
    .card();
