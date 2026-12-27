// Generated from the card store by `just card header`: notes go below the end marker.
//! Rooftop Storm {5}{U}
//! Enchantment
//!
//! You may pay {0} rather than pay the mana cost for Zombie creature spells you cast.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RooftopStorm
    .abilities(&[Ability::rule_change(&RuleChange::pay_instead(
        Players::You,
        Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Subtype(Subtype::Zombie),
        ]),
        mana("{0}"),
    ))])
    .card();
