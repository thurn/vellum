// Generated from the card store by `just card header`: notes go below the end marker.
//! The Weatherseed Treaty {2}{G}
//! Enchantment — Saga
//!
//! Read ahead (Choose a chapter and start with that many lore counters. Add one after your draw
//! step. Skipped chapters don't trigger. Sacrifice after III.)
//! I — Search your library for a basic land card, put it onto the battlefield tapped, then shuffle.
//! II — Create a 1/1 green Saproling creature token.
//! III — Domain — Target creature you control gets +X/+X and gains trample until end of turn, where
//! X is the number of basic land types among lands you control.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: The Weatherseed Treaty
static SAPROLING: CardDef = Token::SaprolingToken.card();

pub static CARD: CardDef = Printed::TheWeatherseedTreaty
    .keywords(Keywords::READ_AHEAD)
    .abilities(&[
        Ability::chapter(1).effect(&search(
            you(),
            Filter::All(&[
                Filter::Types(Types::LAND),
                Filter::Supertypes(Supertypes::BASIC),
            ]),
            Found::OntoBattlefieldTapped,
        )),
        Ability::chapter(2).effect(&create_tokens(you(), &SAPROLING, 1)),
        Ability::chapter(3)
            .where_x()
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
            ))
            .effect(&modify(
                target(),
                &[
                    Modification::pt_by(
                        &Amount::Distinct(
                            Quality::BasicLandType,
                            &permanents(Filter::All(&[
                                Filter::Types(Types::LAND),
                                Filter::Whose(&Players::You),
                            ])),
                        ),
                        &Amount::Distinct(
                            Quality::BasicLandType,
                            &permanents(Filter::All(&[
                                Filter::Types(Types::LAND),
                                Filter::Whose(&Players::You),
                            ])),
                        ),
                        PtSigns::Plus,
                    ),
                    Modification::AddKeywords(Keywords::TRAMPLE),
                ],
                Duration::EndOfTurn,
            )),
    ])
    .wordings(&[Wording::of(0).refers(&[(0, Reference::It)])])
    .flavor_words(&[FlavorWord::new(2, "Domain")])
    .card()
    .creating(&[&SAPROLING]);
