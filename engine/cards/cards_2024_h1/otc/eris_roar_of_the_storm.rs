// Generated from the card store by `just card header`: notes go below the end marker.
//! Eris, Roar of the Storm {8}{U}{R}
//! Legendary Creature — Elemental Warlock, 4/4
//!
//! This spell costs {2} less to cast for each different mana value among instant and sorcery cards
//! in your graveyard.
//! Flying, prowess
//! Whenever you cast your second spell each turn, create a 4/4 red Dragon Elemental creature token
//! with flying and prowess.
// End of the generated card header.

use crate::prelude::*;
// Token printings as made by: Eris, Roar of the Storm
static DRAGON_ELEMENTAL: CardDef = Token::DragonElementalToken
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::prowess()])
    .card();

/// "Instant and sorcery cards in your graveyard."
const INSTANTS_AND_SORCERIES: Objects = Objects::All {
    zone: Zone::Graveyard,
    filter: Filter::All(&[
        Filter::AnyOf(&[Filter::Types(Types::INSTANT), Filter::Types(Types::SORCERY)]),
        Filter::Owned(&Players::You),
    ]),
};

pub static CARD: CardDef = Printed::ErisRoarOfTheStorm
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::rule_change(&RuleChange::spell_costs(
            Players::You,
            Filter::Any,
            SpellCost::LessManaForEach(&(
                mana("{2}"),
                Amount::Distinct(Quality::ManaValue, &INSTANTS_AND_SORCERIES),
            )),
        ))
        .on_the_stack(),
        Ability::prowess(),
        Ability::triggered(
            &Trigger::casts(Players::You, Filter::Any).numbered(CastNumber::ByCaster(2)),
        )
        .effect(&create_tokens(you(), &DRAGON_ELEMENTAL, 1)),
    ])
    .card()
    .creating(&[&DRAGON_ELEMENTAL]);
