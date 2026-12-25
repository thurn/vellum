// Generated from the card store by `just card header`: notes go below the end marker.
//! Thalia and The Gitrog Monster {1}{W}{B}{G}
//! Legendary Creature — Human Frog Horror, 4/4
//!
//! First strike, deathtouch
//! You may play an additional land on each of your turns.
//! Creatures and nonbasic lands your opponents control enter tapped.
//! Whenever Thalia and The Gitrog Monster attacks, sacrifice a creature or land, then draw a card.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ThaliaAndTheGitrogMonster
    .keywords(Keywords::DEATHTOUCH.union(Keywords::FIRST_STRIKE))
    .abilities(&[
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::ExtraLandPlays(1),
            when: When::AsUsual,
        }),
        Ability::replacing(&Replacement::enter_tapped(&Filter::All(&[
            Filter::AnyOf(&[
                Filter::Types(Types::CREATURE),
                Filter::All(&[
                    Filter::Types(Types::LAND),
                    Filter::Not(&Filter::Supertypes(Supertypes::BASIC)),
                ]),
            ]),
            Filter::Whose(&Players::EachOpponent),
        ]))),
        whenever_attacks(&sequence(&[
            sacrifice_chosen(
                you(),
                Filter::AnyOf(&[Filter::Types(Types::CREATURE), Filter::Types(Types::LAND)]),
                1,
            ),
            draw(you(), 1),
        ])),
    ])
    .wordings(&[Wording::of(2).joined(&[Join::Then])])
    .card();
