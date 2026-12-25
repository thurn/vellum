// Generated from the card store by `just card header`: notes go below the end marker.
//! Fang of the Pack {5}{G}
//! Creature — Wolf, 5/3
//!
//! Melee (Whenever this creature attacks, it gets +1/+1 until end of turn for each opponent you
//! attacked this combat.)
//! At the beginning of combat on your turn, another target creature you control gains melee until
//! end of turn. (If a creature has multiple instances of melee, each triggers separately.)
// End of the generated card header.
// Provisional (unread 1377d5b3af68, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FangOfThePack
    .abilities(&[
        Ability::MELEE,
        Ability::triggered(&Trigger::step(TurnStep::BeginningOfCombat, Players::You))
            .target(
                &TargetSpec::one(
                    TargetKind::Permanent,
                    Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
                )
                .other(),
            )
            .effect(&modify(
                target(),
                &[Modification::grant(0)],
                Duration::EndOfTurn,
            )),
    ])
    .grants(&[Ability::MELEE])
    .card();
