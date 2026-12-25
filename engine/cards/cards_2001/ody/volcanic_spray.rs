// Generated from the card store by `just card header`: notes go below the end marker.
//! Volcanic Spray {1}{R}
//! Sorcery
//!
//! Volcanic Spray deals 1 damage to each creature without flying and each player.
//! Flashback {1}{R} (You may cast this card from your graveyard for its flashback cost. Then exile
//! it.)
// End of the generated card header.
// Provisional (unread f392c68d4bcb, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::VolcanicSpray
    .abilities(&[Ability::spell().effect(&Effect::DealDamage {
        to: Recipients::Both(
            each_player(),
            permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Not(&Filter::Keywords(Keywords::FLYING)),
            ])),
        ),
        amount: Amount::Fixed(1),
    })])
    .casting(&[CastingOption::Flashback {
        cost: mana("{1}{R}"),
        parts: &[],
    }])
    .card();
