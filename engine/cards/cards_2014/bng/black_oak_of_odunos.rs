// Generated from the card store by `just card header`: notes go below the end marker.
//! Black Oak of Odunos {2}{B}
//! Creature — Zombie Treefolk, 0/5
//!
//! Defender
//! {B}, Tap another untapped creature you control: This creature gets +1/+1 until end of turn.
// End of the generated card header.
// Provisional (unread b96a163c61e1, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::cost::{Chosen, Measure};

pub static CARD: CardDef = Printed::BlackOakOfOdunos
    .keywords(Keywords::DEFENDER)
    .abilities(&[Ability::activated(Cost::of(
        mana("{B}"),
        &[CostPart::Chosen(
            CostAction::Tap,
            Chosen {
                zone: Zone::Battlefield,
                filter: Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Whose(&Players::You),
                ]),
                other: true,
                measure: Measure::Count(1),
            },
        )],
    ))
    .effect(&modify(
        this(),
        &[Modification::ModifyPt(1, 1)],
        Duration::EndOfTurn,
    ))])
    .card();
