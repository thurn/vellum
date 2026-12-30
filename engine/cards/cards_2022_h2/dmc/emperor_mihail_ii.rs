// Generated from the card store by `just card header`: notes go below the end marker.
//! Emperor Mihail II {1}{U}{U}
//! Legendary Creature — Merfolk Noble, 3/3
//!
//! You may look at the top card of your library any time.
//! You may cast Merfolk spells from the top of your library.
//! Whenever you cast a Merfolk spell, you may pay {1}. If you do, create a 1/1 blue Merfolk
//! creature token.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static MERFOLK: CardDef = Token::MerfolkToken.card();

pub static CARD: CardDef = Printed::EmperorMihailIi
    .abilities(&[
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::Player(PlayerRules::LOOK_AT_TOP_OF_LIBRARY),
            when: When::AsUsual,
        }),
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::CastFromLibraryTop {
                spells: Filter::Subtype(Subtype::Merfolk),
                pay_life: false,
            },
            when: When::AsUsual,
        }),
        Ability::triggered(&Trigger::casts(
            Players::You,
            Filter::Subtype(Subtype::Merfolk),
        ))
        .effect(&sequence(&[
            may_pay(you(), mana("{1}")),
            if_then(if_you_do(), &create_tokens(you(), &MERFOLK, 1)),
        ])),
    ])
    .card()
    .creating(&[&MERFOLK]);
