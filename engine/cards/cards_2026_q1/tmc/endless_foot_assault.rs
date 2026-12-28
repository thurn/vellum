// Generated from the card store by `just card header`: notes go below the end marker.
//! Endless Foot Assault {2}{W}
//! Enchantment
//!
//! Squad {1}{W} (As an additional cost to cast this spell, you may pay {1}{W} any number of times.
//! When this enchantment enters, create that many tokens that are copies of it.)
//! Whenever you attack, for each opponent, create a 1/1 black Ninja creature token that's tapped
//! and attacking that player.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static NINJA: CardDef = Token::NinjaToken.card();

pub static CARD: CardDef = Printed::EndlessFootAssault
    .abilities(&[
        Ability::SQUAD,
        Ability::triggered(&Trigger::attack(Players::You)).effect(&for_each_player(
            each_opponent(),
            &create_tokens_arriving(
                you(),
                &NINJA,
                Amount::Fixed(1),
                Arrival::attacking_that_player(),
            ),
        )),
    ])
    .casting(&[CastingOption::squad(mana("{1}{W}"))])
    .card()
    .creating(&[&NINJA]);
