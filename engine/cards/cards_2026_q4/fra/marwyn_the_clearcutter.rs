// Generated from the card store by `just card header`: notes go below the end marker.
//! Marwyn, the Clearcutter {R}
//! Legendary Creature — Elf Warrior, 2/1
//!
//! {2}, {T}, Sacrifice an artifact or land: Draw a card.
// End of the generated card header.
// Phase draft 8344f50dd7dd: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MarwynTheClearcutter
    .abilities(&[Ability::activated(Cost::of(
        mana("{2}"),
        &[
            CostPart::TAP,
            CostPart::sacrifice(Filter::AnyOf(&[
                Filter::Types(Types::ARTIFACT),
                Filter::Types(Types::LAND),
            ])),
        ],
    ))
    .effect(&draw(you(), 1))])
    .card();
