// Generated from the card store by `just card header`: notes go below the end marker.
//! Elspeth, Undaunted Hero {2}{W}{W}{W}
//! Legendary Planeswalker — Elspeth, loyalty 5
//!
//! +2: Put a +1/+1 counter on each of up to two target creatures.
//! −2: Search your library and/or graveyard for a card named Sunlit Hoplite and put it onto the
//! battlefield. If you search your library this way, shuffle.
//! −8: Until end of turn, creatures you control gain flying and get +X/+X, where X is your devotion
//! to white.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
pub static CARD: CardDef = Printed::ElspethUndauntedHero
    .abilities(&[
        Ability::activated(Cost::loyalty(2))
            .target(&TargetSpec::up_to(
                2,
                TargetKind::Permanent,
                Filter::Types(Types::CREATURE),
            ))
            .effect(&add_counters(target(), CounterKind::PlusOne, 1)),
        Ability::activated(Cost::loyalty(-2)).effect(&Effect::SearchZones {
            searcher: Players::You,
            owner: &Players::You,
            zones: &[Zone::Library, Zone::Graveyard],
            filter: Filter::Named("Sunlit Hoplite"),
            count: Amount::Fixed(1),
            found: Found::OntoBattlefield,
            either: true,
        }),
        Ability::activated(Cost::loyalty(-8))
            .where_x()
            .effect(&modify(
                permanents(Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Whose(&Players::You),
                ])),
                &[
                    Modification::AddKeywords(Keywords::FLYING),
                    Modification::pt_by(
                        &Amount::Devotion {
                            players: Players::You,
                            colors: Colors::WHITE,
                        },
                        &Amount::Devotion {
                            players: Players::You,
                            colors: Colors::WHITE,
                        },
                        PtSigns::Plus,
                    ),
                ],
                Duration::EndOfTurn,
            )),
    ])
    .wordings(&[Wording::of(2).joined(&[Join::And])])
    .card();
