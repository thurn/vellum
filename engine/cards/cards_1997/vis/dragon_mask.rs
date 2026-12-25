// Generated from the card store by `just card header`: notes go below the end marker.
//! Dragon Mask {3}
//! Artifact
//!
//! {3}, {T}: Target creature you control gets +2/+2 until end of turn. Return it to its owner's
//! hand at the beginning of the next end step. (Return it only if it's on the battlefield.)
// End of the generated card header.
// Provisional (unread 694cecef5cbd, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DragonMask
    .abilities(&[
        Ability::activated(Cost::of(mana("{3}"), &[CostPart::TAP]))
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
            ))
            .effect(&sequence(&[
                modify(
                    target(),
                    &[Modification::ModifyPt(2, 2)],
                    Duration::EndOfTurn,
                ),
                delay_with(1, target()),
            ])),
        Ability::triggered(&Trigger::step(TurnStep::End, Players::EachPlayer).next())
            .effect(&return_to_hand(carried_object())),
    ])
    .card();
