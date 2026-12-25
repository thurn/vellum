// Generated from the card store by `just card header`: notes go below the end marker.
//! Hightide Hermit {4}{U}
//! Creature — Crab, 4/4
//!
//! Defender
//! When this creature enters, you get {E}{E}{E}{E} (four energy counters).
//! Pay {E}{E}: This creature can attack this turn as though it didn't have defender.
// End of the generated card header.
// Provisional (unread 1aeb92ea5a85, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::HightideHermit
    .keywords(Keywords::DEFENDER)
    .abilities(&[
        when_enters(&add_player_counters(you(), CounterKind::Energy, 4)),
        Ability::activated(Cost::of_parts(&[CostPart::PayCounters(
            CounterKind::Energy,
            2,
        )]))
        .effect(&Effect::ChangeRule {
            rule: &attack_despite_defender(Objects::This),
            duration: Duration::EndOfTurn,
        }),
    ])
    .card();
