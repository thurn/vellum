// Generated from the card store by `just card header`: notes go below the end marker.
//! Ward of Bones {6}
//! Artifact
//!
//! Each opponent who controls more creatures than you can't cast creature spells. The same is true
//! for artifacts and enchantments.
//! Each opponent who controls more lands than you can't play lands.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "Each opponent who controls more [types] than you can't cast [types] spells."
const fn outnumbered_cant_cast(types: Types) -> RuleChange {
    RuleChange {
        players: Players::OpponentsControllingMore(types),
        what: Governed::CastSpells(Filter::Types(types)),
        when: When::Never,
    }
}

pub static CARD: CardDef = Printed::WardOfBones
    .abilities(&[
        Ability::rule_change(&outnumbered_cant_cast(Types::CREATURE)),
        Ability::rule_change(&outnumbered_cant_cast(Types::ARTIFACT)),
        Ability::rule_change(&outnumbered_cant_cast(Types::ENCHANTMENT)),
        Ability::rule_change(&RuleChange {
            players: Players::OpponentsControllingMore(Types::LAND),
            what: Governed::PlayLands,
            when: When::Never,
        }),
    ])
    .card();
