// Generated from the card store by `just card header`: notes go below the end marker.
//! Fall of Gil-galad {1}{G}
//! Enchantment — Saga
//!
//! (As this Saga enters and after your draw step, add a lore counter. Sacrifice after III.)
//! I — Scry 2.
//! II — Put two +1/+1 counters on target creature you control.
//! III — Until end of turn, target creature you control gains "When this creature dies, draw two
//! cards." Then that creature fights up to one other target creature.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
const YOURS: Filter = Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]);

pub static CARD: CardDef = Printed::FallOfGilGalad
    .abilities(&[
        Ability::chapter(1).effect(&scry(you(), 2)),
        Ability::chapter(2)
            .target(&TargetSpec::one(TargetKind::Permanent, YOURS))
            .effect(&add_counters(target(), CounterKind::PlusOne, 2)),
        Ability::chapter(3)
            .targeting(&[
                TargetSpec::one(TargetKind::Permanent, YOURS),
                TargetSpec::up_to_one(TargetKind::Permanent, Filter::Types(Types::CREATURE))
                    .distinct(),
            ])
            .effect(&sequence(&[
                modify(target(), &[Modification::grant(0)], Duration::EndOfTurn),
                fight(target(), nth_target(1)),
            ])),
    ])
    .grants(&[Ability::triggered(&Trigger::DIES).effect(&draw(you(), 2))])
    .card();
