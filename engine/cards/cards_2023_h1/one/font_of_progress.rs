// Generated from the card store by `just card header`: notes go below the end marker.
//! Font of Progress {U}
//! Artifact
//!
//! This artifact enters with two oil counters on it.
//! {3}, {T}: Target player mills X cards, where X is the number of oil counters on this artifact.
// End of the generated card header.
// Phase draft de424487c4a7: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FontOfProgress
    .abilities(&[
        Ability::replacing(&Replacement::enters_with_counters(
            CounterKind::Oil,
            &Amount::Fixed(2),
        )),
        Ability::activated(Cost::of(mana("{3}"), &[CostPart::TAP]))
            .where_x()
            .target(&TargetSpec::player())
            .effect(&Effect::Mill {
                player: target_player(),
                count: Amount::Counters(Objects::This, CounterKind::Oil),
            }),
    ])
    .card();
