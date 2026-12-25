// Generated from the card store by `just card header`: notes go below the end marker.
//! Cinderhaze Wretch {4}{B}
//! Creature — Elemental Shaman, 3/2
//!
//! {T}: Target player discards a card. Activate only during your turn.
//! Put a -1/-1 counter on this creature: Untap this creature.
// End of the generated card header.
// Provisional (unread b94732399d54, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CinderhazeWretch
    .abilities(&[
        Ability::activated(Cost::TAP)
            .during_your_turn()
            .target(&TargetSpec::player())
            .effect(&discard(target_player(), 1)),
        Ability::activated(Cost::of_parts(&[CostPart::This(CostAction::PutCounters(
            CounterKind::MinusOne,
            1,
        ))]))
        .effect(&Effect::Untap(this())),
    ])
    .card();
