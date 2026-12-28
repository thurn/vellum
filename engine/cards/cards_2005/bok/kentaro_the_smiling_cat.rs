// Generated from the card store by `just card header`: notes go below the end marker.
//! Kentaro, the Smiling Cat {1}{W}
//! Legendary Creature — Human Samurai, 2/1
//!
//! Bushido 1 (Whenever this creature blocks or becomes blocked, it gets +1/+1 until end of turn.)
//! You may pay {X} rather than pay the mana cost for Samurai spells you cast, where X is that
//! spell's mana value.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::KentaroTheSmilingCat
    .abilities(&[
        Ability::bushido(1),
        Ability::rule_change(&RuleChange::pay_mana_value_instead(
            Players::You,
            Filter::Subtype(Subtype::Samurai),
        )),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
