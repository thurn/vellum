// Generated from the card store by `just card header`: notes go below the end marker.
//! Storm, Force of Nature {1}{G}{U}{R}
//! Legendary Creature — Mutant Hero, 3/4
//!
//! Flying, vigilance
//! Ceaseless Tempest — Whenever Storm deals combat damage to a player, the next instant or sorcery
//! spell you cast this turn has storm. (When you cast it, copy it for each spell cast before it
//! this turn. You may choose new targets for the copies.)
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::StormForceOfNature
    .keywords(Keywords::FLYING.union(Keywords::VIGILANCE))
    .abilities(&[
        Ability::triggered(&Trigger::DEALS_COMBAT_DAMAGE_TO_A_PLAYER).effect(&Effect::Keyword(
            &KeywordEffect::NextSpell(NextSpellEffect::NextSpellHasStorm(
                you(),
                &RuleChange {
                    players: Players::You,
                    what: Governed::CastSpells(instant_or_sorcery()),
                    when: When::AsUsual,
                },
            )),
        )),
    ])
    .flavor_words(&[FlavorWord::new(0, "Ceaseless Tempest")])
    .card();
