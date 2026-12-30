// Generated from the card store by `just card header`: notes go below the end marker.
//! Radiant Flames {2}{R}
//! Sorcery
//!
//! Converge — Radiant Flames deals X damage to each creature, where X is the number of colors of
//! mana spent to cast this spell.
// End of the generated card header.
// Provisional (unread 9206010abfd6, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RadiantFlames
    .abilities(&[Ability::spell().where_x().effect(&Effect::DealDamage {
        to: Recipients::Permanents(permanents(Filter::Types(Types::CREATURE))),
        amount: Amount::Paid(PaidAmount::ColorsSpent),
    })])
    .flavor_words(&[FlavorWord::new(0, "Converge")])
    .card();
