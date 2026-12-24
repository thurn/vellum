// Generated from the card store by `just card header`: notes go below the end marker.
//! Marwyn, the Clearcutter {R}
//! Legendary Creature — Elf Warrior, 2/1
//!
//! {2}, {T}, Sacrifice an artifact or land: Draw a card.
// End of the generated card header.
// Provisional (unread 8344f50dd7dd, rulings, ui): `just set debt` says what is left to settle.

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
