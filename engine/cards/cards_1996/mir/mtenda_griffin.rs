// Generated from the card store by `just card header`: notes go below the end marker.
//! Mtenda Griffin {3}{W}
//! Creature — Griffin, 2/2
//!
//! Flying
//! {W}, {T}: Return this creature to its owner's hand and return target Griffin card from your
//! graveyard to your hand. Activate only during your upkeep.
// End of the generated card header.
// Provisional (unread b3630fed48c8, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MtendaGriffin
    .keywords(Keywords::FLYING)
    .abilities(
        &[Ability::activated(Cost::of(mana("{W}"), &[CostPart::TAP]))
            .only_if(&Condition::During {
                turn: Some(Players::You),
                point: TurnPoint::Step(TurnStep::Upkeep),
            })
            .target(&TargetSpec::one(
                TargetKind::GraveyardCard,
                Filter::All(&[
                    Filter::Subtype(Subtype::Griffin),
                    Filter::Whose(&Players::You),
                ]),
            ))
            .effect(&sequence(&[
                return_to_hand(this()),
                return_to_hand(target()),
            ]))],
    )
    .wordings(&[Wording::of(0)
        .joined(&[Join::And])
        .refers(&[(1, Reference::It)])])
    .card();
