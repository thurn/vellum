// Generated from the card store by `just card header`: notes go below the end marker.
//! Bejeweled Warg {1}{G}
//! Creature — Wolf, 3/2
//!
//! Trample
//! Whenever this creature deals combat damage to a player, choose one —
//! • Put a +1/+1 counter on target Wolf you control.
//! • Create a Treasure token. (It's an artifact with "{T}, Sacrifice this token: Add one mana of
//! any color.")
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::TREASURE;

static REWARDS: Modal = Modal::choose_one(&[
    Mode::new(
        &add_counters(target(), CounterKind::PlusOne, 1),
        &[TargetSpec::permanent(Filter::All(&[
            Filter::Subtype(Subtype::Wolf),
            yours(),
        ]))],
    ),
    Mode::new(&create_tokens(you(), &TREASURE, 1), &[]),
]);

pub static CARD: CardDef = Printed::BejeweledWarg
    .keywords(Keywords::TRAMPLE)
    .abilities(&[
        Ability::triggered(&Trigger::DEALS_COMBAT_DAMAGE_TO_A_PLAYER).choosing(&REWARDS),
    ])
    .card()
    .creating(&[&TREASURE]);
