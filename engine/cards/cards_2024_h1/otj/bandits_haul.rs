// Generated from the card store by `just card header`: notes go below the end marker.
//! Bandit's Haul {3}
//! Artifact
//!
//! Whenever you commit a crime, put a loot counter on this artifact. This ability triggers only
//! once each turn. (Targeting opponents, anything they control, and/or cards in their graveyards is
//! a crime.)
//! {T}: Add one mana of any color.
//! {2}, {T}, Remove two loot counters from this artifact: Draw a card.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BanditsHaul
    .abilities(&[
        Ability::triggered(&Trigger::YOU_COMMIT_A_CRIME)
            .triggers_once_each_turn()
            .effect(&add_counters(this(), CounterKind::Loot, 1)),
        Ability::tap_for_mana(ManaSet::any_color(1)),
        Ability::activated(Cost::of(
            mana("{2}"),
            &[CostPart::TAP, CostPart::remove_n(CounterKind::Loot, 2)],
        ))
        .effect(&draw(you(), 1)),
    ])
    .card();
