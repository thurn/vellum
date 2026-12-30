// Generated from the card store by `just card header`: notes go below the end marker.
//! Damping Engine {4}
//! Artifact
//!
//! A player who controls more permanents than each other player can't play lands or cast artifact,
//! creature, or enchantment spells. That player may sacrifice a permanent of their choice for that
//! player to ignore this effect until end of turn.
// End of the generated card header.
// Provisional (oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "A player who controls more permanents than each other player can't [`what`]."
const fn leader_cant(what: Governed) -> RuleChange {
    RuleChange {
        players: Players::ControllingMostPermanents,
        what,
        when: When::Never,
    }
}

pub static CARD: CardDef = Printed::DampingEngine
    .abilities(&[
        Ability::rule_change(&leader_cant(Governed::PlayLands)),
        Ability::rule_change(&leader_cant(Governed::CastSpells(Filter::Types(
            Types::ARTIFACT
                .union(Types::CREATURE)
                .union(Types::ENCHANTMENT),
        ))))
        .in_paragraph_before(),
        Ability::sacrifice_to_ignore(Cost::of_parts(&[CostPart::sacrifice(Filter::Any)]))
            .in_paragraph_before(),
    ])
    .card();
