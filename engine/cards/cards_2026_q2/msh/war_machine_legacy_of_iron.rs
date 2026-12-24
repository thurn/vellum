// Generated from the card store by `just card header`: notes go below the end marker.
//! War Machine, Legacy of Iron {2}{R/W}
//! Legendary Artifact Creature — Human Hero, 1/3
//!
//! Flying
//! At the beginning of combat on your turn, another target creature you control gets +X/+0 until
//! end of turn, where X is War Machine's power.
// End of the generated card header.
// Provisional (unread 58cd707c90ec, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::WarMachineLegacyOfIron
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::BeginningOfCombat, Players::You))
            .where_x()
            .target(
                &TargetSpec::one(
                    TargetKind::Permanent,
                    Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
                )
                .other(),
            )
            .effect(&modify(
                target(),
                &[Modification::plus_pt_by(
                    &Amount::Power(Objects::This),
                    &Amount::Fixed(0),
                )],
                Duration::EndOfTurn,
            )),
    ])
    .card();
