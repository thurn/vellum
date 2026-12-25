// Generated from the card store by `just card header`: notes go below the end marker.
//! Cost of Brilliance {2}{B}
//! Sorcery
//!
//! Target player draws two cards and loses 2 life. Put a +1/+1 counter on up to one target
//! creature.
// End of the generated card header.
// Provisional (unread d0871e0cc4c3, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CostOfBrilliance
    .abilities(&[Ability::spell()
        .joined(&[vellum_card::Join::And, vellum_card::Join::Stop])
        .targeting(&[
            TargetSpec::player(),
            TargetSpec::up_to_one(TargetKind::Permanent, Filter::Types(Types::CREATURE)),
        ])
        .effect(&sequence(&[
            draw(target_player(), 2),
            lose_life(target_player(), 2),
            add_counters(nth_target(1), CounterKind::PlusOne, 1),
        ]))])
    .card();
