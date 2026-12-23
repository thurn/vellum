// Generated from the card store by `just card header`: notes go below the end marker.
//! Madame Web, Clairvoyant {4}{U}{U}
//! Legendary Creature — Mutant Advisor, 4/4
//!
//! You may look at the top card of your library any time.
//! You may cast Spider spells and noncreature spells from the top of your library.
//! Whenever you attack, you may mill a card. (You may put the top card of your library into your
//! graveyard.)
// End of the generated card header.
// Provisional (proof, rulings, sampled): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MadameWebClairvoyant
    .abilities(&[
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::Player(PlayerRules::LOOK_AT_TOP_OF_LIBRARY),
            when: When::AsUsual,
        }),
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::CastFromLibraryTop {
                spells: Filter::AnyOf(&[Filter::Subtype(Subtype::Spider), noncreature()]),
                pay_life: false,
            },
            when: When::AsUsual,
        }),
        Ability::triggered(&Trigger::attack(Players::You)).effect(&may(you(), &mill(you(), 1))),
    ])
    .card();
