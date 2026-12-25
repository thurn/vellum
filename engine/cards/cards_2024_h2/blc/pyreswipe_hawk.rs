// Generated from the card store by `just card header`: notes go below the end marker.
//! Pyreswipe Hawk {3}{R}{R}
//! Creature — Elemental Bird, 4/4
//!
//! Flying, haste
//! Whenever this creature attacks, it gets +X/+0 until end of turn, where X is the greatest mana
//! value among artifacts you control.
//! Whenever you expend 6, gain control of up to one target artifact for as long as you control this
//! creature. (You expend 6 as you spend your sixth total mana to cast spells during a turn.)
// End of the generated card header.
// Provisional (unread f27b52a0de12, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PyreswipeHawk
    .keywords(Keywords::FLYING.union(Keywords::HASTE))
    .abilities(&[
        Ability::triggered(&Trigger::ATTACKS)
            .where_x()
            .effect(&modify(
                this(),
                &[Modification::plus_pt_by(
                    &Amount::Greatest(
                        Stat::ManaValue,
                        &permanents(Filter::All(&[
                            Filter::Types(Types::ARTIFACT),
                            Filter::Whose(&Players::You),
                        ])),
                    ),
                    &Amount::Fixed(0),
                )],
                Duration::EndOfTurn,
            )),
        Ability::triggered(&Trigger::expends(Players::You, 6))
            .target(&TargetSpec::up_to_one(
                TargetKind::Permanent,
                Filter::Types(Types::ARTIFACT),
            ))
            .effect(&modify(
                target(),
                &[Modification::Control],
                Duration::WhileSource(SourceBound::YOU_CONTROL),
            )),
    ])
    .card();
