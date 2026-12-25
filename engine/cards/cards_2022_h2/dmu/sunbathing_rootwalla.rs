// Generated from the card store by `just card header`: notes go below the end marker.
//! Sunbathing Rootwalla {1}{G}
//! Creature — Lizard, 2/2
//!
//! Domain — {3}{G}: Until end of turn, this creature gets +1/+1 for each basic land type among
//! lands you control. Activate only once each turn.
// End of the generated card header.
// Provisional (unread 24aece7fb919, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SunbathingRootwalla
    .abilities(&[Ability::activated(Cost::mana(mana("{3}{G}")))
        .once_each_turn()
        .domain()
        .effect(&modify(
            this(),
            &[Modification::plus_pt_by(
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
            Duration::EndOfTurn,
        ))])
    .card();
