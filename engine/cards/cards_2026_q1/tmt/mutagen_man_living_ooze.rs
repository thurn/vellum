// Generated from the card store by `just card header`: notes go below the end marker.
//! Mutagen Man, Living Ooze {X}{G}{G}
//! Legendary Creature — Ooze Mutant, 2/3
//!
//! Trample
//! Activated abilities of artifact tokens you control cost {1} less to activate.
//! When Mutagen Man enters, create X Mutagen tokens. (They're artifacts with "{1}, {T}, Sacrifice
//! this token: Put a +1/+1 counter on target creature. Activate only as a sorcery.")
// End of the generated card header.
// Provisional (unread a4b69ad497e4, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::MUTAGEN;

pub static CARD: CardDef = Printed::MutagenManLivingOoze
    .keywords(Keywords::TRAMPLE)
    .abilities(&[
        Ability::rule_change(&RuleChange::ability_costs(
            Players::EachPlayer,
            AbilityCost {
                sources: AbilitySources::Matching(Filter::All(&[
                    Filter::Types(Types::ARTIFACT),
                    Filter::Whose(&Players::You),
                    Filter::Token,
                ])),
                mana_abilities: true,
                less: 1,
                min_mana: 0,
                more: 0,
                only: CostedAbilities::Any,
                targeting: None,
            },
        )),
        when_enters(&create_tokens_arriving(
            you(),
            &MUTAGEN,
            Amount::X,
            Arrival::NONE,
        )),
    ])
    .card()
    .creating(&[&MUTAGEN]);
