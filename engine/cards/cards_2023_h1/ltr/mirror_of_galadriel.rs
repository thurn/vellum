// Generated from the card store by `just card header`: notes go below the end marker.
//! Mirror of Galadriel {2}
//! Legendary Artifact
//!
//! {5}, {T}: Scry 1, then draw a card. This ability costs {1} less to activate for each legendary
//! creature you control.
// End of the generated card header.
// Provisional (unread d72172ccc162, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MirrorOfGaladriel
    .abilities(
        &[Ability::activated(Cost::of(mana("{5}"), &[CostPart::TAP]))
            .costs_less_by(&Amount::Count(&permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
                Filter::Supertypes(Supertypes::LEGENDARY),
            ]))))
            .effect(&sequence(&[scry(you(), 1), draw(you(), 1)]))],
    )
    .wordings(&[Wording::of(0).joined(&[Join::Then])])
    .card();
