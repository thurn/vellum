// Generated from the card store by `just card header`: notes go below the end marker.
//! Rubblehulk {4}{R}{G}
//! Creature — Elemental, */*
//!
//! Rubblehulk's power and toughness are each equal to the number of lands you control.
//! Bloodrush — {1}{R}{G}, Discard this card: Target attacking creature gets +X/+X until end of
//! turn, where X is the number of lands you control.
// End of the generated card header.
// Provisional (unread 67dca0a10298, proof, oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Rubblehulk
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::This,
            condition: None,
            modifications: &[pt_are(
                &Amount::Count(&permanents(Filter::All(&[
                    Filter::Types(Types::LAND),
                    Filter::Whose(&Players::You),
                ]))),
                &Amount::Count(&permanents(Filter::All(&[
                    Filter::Types(Types::LAND),
                    Filter::Whose(&Players::You),
                ]))),
            )],
        }),
        Ability::activated(Cost::of(mana("{1}{R}{G}"), &[CostPart::DISCARD]))
            .in_hand()
            .where_x()
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[Filter::Types(Types::CREATURE), Filter::Attacking]),
            ))
            .effect(&modify(
                target(),
                &[Modification::plus_pt_by(
                    &Amount::Count(&permanents(Filter::All(&[
                        Filter::Types(Types::LAND),
                        Filter::Whose(&Players::You),
                    ]))),
                    &Amount::Count(&permanents(Filter::All(&[
                        Filter::Types(Types::LAND),
                        Filter::Whose(&Players::You),
                    ]))),
                )],
                Duration::EndOfTurn,
            )),
    ])
    .flavor_words(&[FlavorWord::new(1, "Bloodrush")])
    .card();
