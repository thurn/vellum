// Generated from the card store by `just card header`: notes go below the end marker.
//! Jodah, the Unifier {W}{U}{B}{R}{G}
//! Legendary Creature — Human Wizard, 5/5
//!
//! Legendary creatures you control get +X/+X, where X is the number of legendary creatures you
//! control.
//! Whenever you cast a legendary spell from your hand, exile cards from the top of your library
//! until you exile a legendary nonland card with lesser mana value. You may cast that card without
//! paying its mana cost. Put the rest on the bottom of your library in a random order.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const LEGENDARY: Filter = Filter::Supertypes(Supertypes::LEGENDARY);

pub static CARD: CardDef = Printed::JodahTheUnifier
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
                Filter::Supertypes(Supertypes::LEGENDARY),
            ])),
            condition: None,
            modifications: &[Modification::pt_by(
                &Amount::Count(&permanents(Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Whose(&Players::You),
                    Filter::Supertypes(Supertypes::LEGENDARY),
                ]))),
                &Amount::Count(&permanents(Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Whose(&Players::You),
                    Filter::Supertypes(Supertypes::LEGENDARY),
                ]))),
                PtSigns::Plus,
            )],
        })
        .where_x(),
        Ability::triggered(&const { Trigger::casts_from(Players::You, LEGENDARY, Zone::Hand) })
            .effect(&sequence(&[
                Effect::ExileUntil {
                    player: Players::You,
                    matching: ExileMatch::Card {
                        filter: Filter::All(&[LEGENDARY, nonland()]),
                        below: Some(Amount::ManaValue(Objects::TriggeredOn)),
                    },
                    when_found: &Effect::MayCast {
                        player: Players::You,
                        card: Objects::Those,
                        terms: &CastTerms::FREE,
                        free_below: None,
                        copy: false,
                        face: CastFace::Up,
                        within_x: false,
                        any_number: false,
                        instead: None,
                    },
                },
                Effect::PutIntoLibrary {
                    objects: Objects::Those,
                    position: LibraryPosition::BottomRandom,
                },
            ])),
    ])
    .card();
