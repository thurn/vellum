// Generated from the card store by `just card header`: notes go below the end marker.
//! Vivien, Champion of the Wilds {2}{G}
//! Legendary Planeswalker — Vivien, loyalty 4
//!
//! You may cast creature spells as though they had flash.
//! +1: Until your next turn, up to one target creature gains reach and vigilance.
//! −2: Look at the top three cards of your library. Exile one face down and put the rest on the
//! bottom of your library in any order. For as long as it remains exiled, you may cast it if it's a
//! creature spell.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::VivienChampionOfTheWilds
    .abilities(&[
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::CastSpells(Filter::Types(Types::CREATURE)),
            when: When::AsInstant,
        }),
        Ability::activated(Cost::loyalty(1))
            .target(&TargetSpec::up_to_one(
                TargetKind::Permanent,
                Filter::Types(Types::CREATURE),
            ))
            .effect(&modify(
                target(),
                &[Modification::AddKeywords(
                    Keywords::REACH.union(Keywords::VIGILANCE),
                )],
                Duration::UntilYourNextTurn,
            )),
        Ability::activated(Cost::loyalty(-2)).effect(&sequence(&[
            Effect::Dig {
                player: you(),
                library: None,
                look: Amount::Fixed(3),
                take: Taken::FaceDown(1),
                top: 0,
                top_optional: false,
                rest: LibraryRest::Bottom(LibraryOrder::Any),
            },
            permit_cast(
                you(),
                those(),
                Duration::Indefinite,
                CastTerms::PLAIN.spells(&const { Filter::Types(Types::CREATURE) }),
            ),
        ])),
    ])
    .card();
