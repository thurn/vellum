// Generated from the card store by `just card header`: notes go below the end marker.
//! Crackling Doom {R}{W}{B}
//! Instant
//!
//! Crackling Doom deals 2 damage to each opponent. Each opponent sacrifices a creature with the
//! greatest power among creatures that player controls.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CracklingDoom
    .abilities(&[Ability::spell().effect(&sequence(&[
        deal_damage_to(each_opponent(), 2),
        sacrifice_chosen(
            each_opponent(),
            Filter::All(&[
                creature(),
                Filter::GreatestOfController(Stat::Power, Types::CREATURE),
            ]),
            1,
        ),
    ]))])
    .wordings(&[Wording::of(0).says_that_player_controls()])
    .card();
