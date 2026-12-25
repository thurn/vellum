// Generated from the card store by `just card header`: notes go below the end marker.
//! Howling Gale {1}{G}
//! Instant
//!
//! Howling Gale deals 1 damage to each creature with flying and each player.
//! Flashback {1}{G} (You may cast this card from your graveyard for its flashback cost. Then exile
//! it.)
// End of the generated card header.
// Provisional (unread dc0b6fad298f, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::HowlingGale
    .abilities(&[Ability::spell().effect(&Effect::DealDamage {
        to: Recipients::Both(
            each_player(),
            permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Keywords(Keywords::FLYING),
            ])),
        ),
        amount: Amount::Fixed(1),
    })])
    .casting(&[CastingOption::Flashback {
        cost: mana("{1}{G}"),
        parts: &[],
    }])
    .card();
