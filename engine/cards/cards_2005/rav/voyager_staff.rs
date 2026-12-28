// Generated from the card store by `just card header`: notes go below the end marker.
//! Voyager Staff {1}
//! Artifact
//!
//! {2}, Sacrifice this artifact: Exile target creature. Return the exiled card to the battlefield
//! under its owner's control at the beginning of the next end step.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::VoyagerStaff
    .abilities(&[
        Ability::activated(Cost::of(mana("{2}"), &[CostPart::SACRIFICE]))
            .target(&TargetSpec::creature())
            .effect(&sequence(&[exile(target()), delay_with(1, those())])),
        Ability::triggered(&Trigger::step(TurnStep::End, Players::EachPlayer).next())
            .effect(&return_to_battlefield(carried_object())),
    ])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::It)])])
    .card();
