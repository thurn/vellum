// Generated from the card store by `just card header`: notes go below the end marker.
//! Esior, Wardwing Familiar {1}{U}
//! Legendary Creature — Bird, 1/3
//!
//! Flying
//! Spells your opponents cast that target one or more commanders you control cost {3} more to cast.
//! Partner (You can have two commanders if both have partner.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::EsiorWardwingFamiliar
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::rule_change(&RuleChange::spell_costs(
            Players::EachOpponent,
            Filter::Targets {
                what: &Recipients::Permanents(Objects::All {
                    zone: Zone::Battlefield,
                    filter: Filter::All(&[Filter::Whose(&Players::You), Filter::Commander]),
                }),
                only: false,
            },
            SpellCost::More(3),
        )),
        Ability::commander_keyword(CommanderKeyword::Partner),
    ])
    .wordings(&[Wording::of(0).says_one_or_more()])
    .card();
