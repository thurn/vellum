// Generated from the card store by `just card header`: notes go below the end marker.
//! Territorial Kavu {R}{G}
//! Creature — Kavu, */*
//!
//! Domain — Territorial Kavu's power and toughness are each equal to the number of basic land types
//! among lands you control.
//! Whenever this creature attacks, choose one —
//! • Discard a card. If you do, draw a card.
//! • Exile up to one target card from a graveyard.
// End of the generated card header.
// Provisional (unread 0afd4a33a5f6, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TerritorialKavu
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::This,
            condition: None,
            modifications: &[pt_are(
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
            )],
        })
        .domain(),
        Ability::triggered(&Trigger::ATTACKS).choosing(&Modal::choose_one(&[
            Mode::new(
                &sequence(&[discard(you(), 1), if_then(Condition::Did, &draw(you(), 1))]),
                &[],
            ),
            Mode::new(
                &exile(target()),
                &[TargetSpec::up_to_one(
                    TargetKind::GraveyardCard,
                    Filter::Any,
                )],
            ),
        ])),
    ])
    .card();
