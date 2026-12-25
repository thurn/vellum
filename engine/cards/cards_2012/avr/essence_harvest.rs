// Generated from the card store by `just card header`: notes go below the end marker.
//! Essence Harvest {2}{B}
//! Sorcery
//!
//! Target player loses X life and you gain X life, where X is the greatest power among creatures
//! you control.
// End of the generated card header.
// Provisional (unread 0489d12749ae, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::EssenceHarvest
    .abilities(&[Ability::spell()
        .where_x()
        .target(&TargetSpec::player())
        .effect(&sequence(&[
            Effect::LoseLife {
                player: target_player(),
                amount: Amount::Greatest(
                    Stat::Power,
                    &permanents(Filter::All(&[
                        Filter::Types(Types::CREATURE),
                        Filter::Whose(&Players::You),
                    ])),
                ),
            },
            Effect::GainLife {
                player: you(),
                amount: Amount::Greatest(
                    Stat::Power,
                    &permanents(Filter::All(&[
                        Filter::Types(Types::CREATURE),
                        Filter::Whose(&Players::You),
                    ])),
                ),
            },
        ]))])
    .wordings(&[Wording::of(0).joined(&[Join::And])])
    .card();
