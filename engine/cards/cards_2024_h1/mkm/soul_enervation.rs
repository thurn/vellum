// Generated from the card store by `just card header`: notes go below the end marker.
//! Soul Enervation {3}{B}
//! Enchantment
//!
//! Flash
//! When this enchantment enters, target creature gets -4/-4 until end of turn.
//! Whenever one or more creature cards leave your graveyard, each opponent loses 1 life and you
//! gain 1 life.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef =
    Printed::SoulEnervation
        .keywords(Keywords::FLASH)
        .abilities(&[
            Ability::triggered(&Trigger::ENTERS)
                .target(&TargetSpec::creature())
                .effect(&modify(
                    target(),
                    &[Modification::ModifyPt(-4, -4)],
                    Duration::EndOfTurn,
                )),
            Ability::triggered(
                &const {
                    Trigger::leaves_graveyard(Players::You, Filter::Types(Types::CREATURE))
                        .batched()
                },
            )
            .effect(&sequence(&[
                lose_life(each_opponent(), 1),
                gain_life(you(), 1),
            ])),
        ])
        .wordings(&[Wording::of(1).joined(&[Join::And])])
        .card();
