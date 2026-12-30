// Generated from the card store by `just card header`: notes go below the end marker.
//! Circle of Protection: Shadow {1}{W}
//! Enchantment
//!
//! {1}: The next time a creature of your choice with shadow would deal damage to you this turn,
//! prevent that damage.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CircleOfProtectionShadow
    .abilities(&[Ability::activated(Cost::mana(mana("{1}"))).effect(
        &prevent_next_damage_from_chosen_source(
            Players::You,
            &Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Keywords(Keywords::SHADOW),
            ]),
        ),
    )])
    .card();
