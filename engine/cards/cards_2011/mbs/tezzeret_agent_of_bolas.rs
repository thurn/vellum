// Generated from the card store by `just card header`: notes go below the end marker.
//! Tezzeret, Agent of Bolas {2}{U}{B}
//! Legendary Planeswalker — Tezzeret, loyalty 3
//!
//! +1: Look at the top five cards of your library. You may reveal an artifact card from among them
//! and put it into your hand. Put the rest on the bottom of your library in any order.
//! −1: Target artifact becomes an artifact creature with base power and toughness 5/5.
//! −4: Target player loses X life and you gain X life, where X is twice the number of artifacts you
//! control.
// End of the generated card header.
// Provisional (unread dcc707c844b4, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TezzeretAgentOfBolas
    .abilities(&[
        Ability::activated(Cost::loyalty(1)).effect(&dig(
            you(),
            5,
            Taken::Choose(&may_reveal_into_hand(Filter::Types(Types::ARTIFACT))),
            LibraryOrder::Any,
        )),
        Ability::activated(Cost::loyalty(-1))
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::Types(Types::ARTIFACT),
            ))
            .effect(&modify(
                target(),
                &[
                    Modification::SetBasePt(&Amount::Fixed(5), &Amount::Fixed(5)),
                    Modification::AddTypes(Types::ARTIFACT.union(Types::CREATURE)),
                ],
                Duration::Indefinite,
            )),
        Ability::activated(Cost::loyalty(-4))
            .where_x()
            .target(&TargetSpec::player())
            .effect(&sequence(&[
                Effect::LoseLife {
                    player: target_player(),
                    amount: Amount::Times(
                        2,
                        &Amount::Count(&permanents(Filter::All(&[
                            Filter::Types(Types::ARTIFACT),
                            Filter::Whose(&Players::You),
                        ]))),
                    ),
                },
                Effect::GainLife {
                    player: you(),
                    amount: Amount::Times(
                        2,
                        &Amount::Count(&permanents(Filter::All(&[
                            Filter::Types(Types::ARTIFACT),
                            Filter::Whose(&Players::You),
                        ]))),
                    ),
                },
            ])),
    ])
    .wordings(&[Wording::of(2).joined(&[Join::And])])
    .card();
