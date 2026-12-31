// Generated from the card store by `just card header`: notes go below the end marker.
//! Thelonite Druid {2}{G}
//! Creature — Human Cleric Druid, 1/1
//!
//! {1}{G}, {T}, Sacrifice a creature: Forests you control become 2/3 creatures until end of turn.
//! They're still lands.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TheloniteDruid
    .abilities(&[Ability::activated(Cost::of(
        mana("{1}{G}"),
        &[CostPart::TAP, CostPart::sacrifice(creature())],
    ))
    .effect(&modify(
        permanents(Filter::All(&[Filter::Subtype(Subtype::Forest), yours()])),
        &[
            Modification::SetBasePt(&Amount::Fixed(2), &Amount::Fixed(3)),
            Modification::AddTypes(Types::CREATURE),
        ],
        Duration::EndOfTurn,
    ))])
    .card();
