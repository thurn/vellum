// Generated from the card store by `just card header`: notes go below the end marker.
//! Puffer Extract {5}
//! Artifact
//!
//! {X}, {T}: Target creature you control gets +X/+X until end of turn. Destroy it at the beginning
//! of the next end step.
// End of the generated card header.
// Provisional (unread 5afe520da807, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PufferExtract
    .abilities(&[
        Ability::activated(Cost::of(mana("{X}"), &[CostPart::TAP]))
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
            ))
            .effect(&sequence(&[
                modify(
                    target(),
                    &[Modification::plus_pt_by(&Amount::X, &Amount::X)],
                    Duration::EndOfTurn,
                ),
                delay_with(1, target()),
            ])),
        Ability::triggered(&Trigger::step(TurnStep::End, Players::EachPlayer).next())
            .effect(&destroy(carried_object())),
    ])
    .card();
