// Generated from the card store by `just card header`: notes go below the end marker.
//! Gelid Shackles {W}
//! Snow Enchantment — Aura
//!
//! Enchant creature
//! Enchanted creature can't block, and its activated abilities can't be activated.
//! {S}: Enchanted creature gains defender until end of turn. ({S} can be paid with one mana from a
//! snow source.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GelidShackles
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::Block(Objects::AttachedTo),
            when: When::Never,
        }),
        Ability::rule_change(&RuleChange {
            players: Players::EachPlayer,
            what: Governed::ActivateAbilities {
                sources: AbilitySources::AttachedTo,
                mana_abilities: true,
            },
            when: When::Never,
        })
        .in_paragraph_before(),
        Ability::activated(Cost::mana(mana("{S}"))).effect(&modify(
            Objects::AttachedTo,
            &[Modification::AddKeywords(Keywords::DEFENDER)],
            Duration::EndOfTurn,
        )),
    ])
    .card();
