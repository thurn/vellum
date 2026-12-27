// Generated from the card store by `just card header`: notes go below the end marker.
//! Urban Burgeoning {G}
//! Enchantment — Aura
//!
//! Enchant land
//! Enchanted land has "Untap this land during each other player's untap step."
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "Untap this land during each other player's untap step."
static UNTAPS: RuleChange = RuleChange {
    players: Players::You,
    what: Governed::UntapDuringUntapStepOf {
        objects: Objects::This,
        players: Players::EachOpponent,
    },
    when: When::AsUsual,
};

pub static CARD: CardDef = Printed::UrbanBurgeoning
    .abilities(&[
        Ability::spell().target(&TargetSpec::permanent(Filter::Types(Types::LAND))),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::grant(0)],
        }),
    ])
    .grants(&[Ability::rule_change(&UNTAPS)])
    .card();
