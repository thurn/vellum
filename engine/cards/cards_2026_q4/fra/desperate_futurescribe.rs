// Generated from the card store by `just card header`: notes go below the end marker.
//! Desperate Futurescribe {2}{W}{U}
//! Creature — Kor Scout, 3/4
//!
//! Flying
//! At the beginning of combat on your turn, another target creature you control gets +1/+1 until
//! end of turn. If you've scried or surveilled this turn, put a +1/+1 counter on that creature
//! instead.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DesperateFuturescribe
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::BeginningOfCombat, Players::You))
            .target(&TargetSpec::permanent(creature_you_control()).other())
            .effect(&if_else(
                you_scried_or_surveilled(),
                &add_counters(target(), CounterKind::PlusOne, 1),
                &modify(
                    target(),
                    &[Modification::ModifyPt(1, 1)],
                    Duration::EndOfTurn,
                ),
            )),
    ])
    .card();
