// Generated from the card store by `just card header`: notes go below the end marker.
//! Jaya's Phoenix {4}{R}
//! Creature — Phoenix, 3/3
//!
//! Flying, haste
//! Whenever this creature deals combat damage to a player or planeswalker, copy the next loyalty
//! ability you activate this turn when you activate it. You may choose new targets for the copy.
//! Whenever you cast a planeswalker spell, you may return this card from your graveyard to the
//! battlefield.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "The next loyalty ability you activate this turn".
static NEXT_LOYALTY: Trigger =
    Trigger::activates_loyalty(Players::You, Filter::Any).next_this_turn();

pub static CARD: CardDef = Printed::JayasPhoenix
    .keywords(Keywords::FLYING.union(Keywords::HASTE))
    .abilities(&[
        Ability::triggered(&Trigger::DEALS_COMBAT_DAMAGE_TO_A_PLAYER_OR_PLANESWALKER)
            .effect(&delay(1)),
        Ability::triggered(&NEXT_LOYALTY).effect(&copy_spell(Objects::TriggeredOn)),
        Ability::triggered(
            &const { Trigger::casts(Players::You, Filter::Types(Types::PLANESWALKER)) },
        )
        .in_graveyard()
        .effect(&may(you(), &return_to_battlefield(this()))),
    ])
    .card();
