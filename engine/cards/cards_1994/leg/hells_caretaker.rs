// Generated from the card store by `just card header`: notes go below the end marker.
//! Hell's Caretaker {3}{B}
//! Creature — Horror, 1/1
//!
//! {T}, Sacrifice a creature: Return target creature card from your graveyard to the battlefield.
//! Activate only during your upkeep.
// End of the generated card header.
// Provisional (unread 276c50f657ce, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::HellsCaretaker
    .abilities(&[Ability::activated(Cost::of_parts(&[
        CostPart::TAP,
        CostPart::sacrifice(Filter::Types(Types::CREATURE)),
    ]))
    .only_if(&Condition::During {
        turn: Some(Players::You),
        point: TurnPoint::Step(TurnStep::Upkeep),
    })
    .target(&TargetSpec::one(
        TargetKind::GraveyardCard,
        Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
    ))
    .effect(&return_to_battlefield(target()))])
    .card();
