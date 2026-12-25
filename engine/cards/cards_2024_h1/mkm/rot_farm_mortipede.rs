// Generated from the card store by `just card header`: notes go below the end marker.
//! Rot Farm Mortipede {3}{B}
//! Creature — Insect, 3/4
//!
//! Whenever one or more creature cards leave your graveyard, this creature gets +1/+0 and gains
//! menace and lifelink until end of turn.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef =
    Printed::RotFarmMortipede
        .abilities(&[
            Ability::triggered(
                &const {
                    Trigger::leaves_graveyard(Players::You, Filter::Types(Types::CREATURE))
                        .batched()
                },
            )
            .effect(&modify(
                this(),
                &[
                    Modification::ModifyPt(1, 0),
                    Modification::AddKeywords(Keywords::MENACE.union(Keywords::LIFELINK)),
                ],
                Duration::EndOfTurn,
            )),
        ])
        .card();
