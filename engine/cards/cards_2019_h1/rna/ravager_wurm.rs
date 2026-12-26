// Generated from the card store by `just card header`: notes go below the end marker.
//! Ravager Wurm {3}{R}{G}{G}
//! Creature — Wurm, 4/5
//!
//! Riot (This creature enters with your choice of a +1/+1 counter or haste.)
//! When this creature enters, choose up to one —
//! • This creature fights target creature you don't control.
//! • Destroy target land with an activated ability that isn't a mana ability.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RavagerWurm
    .abilities(&[
        Ability::riot(),
        Ability::triggered(&Trigger::ENTERS).choosing(&Modal::choose(
            ModeCount::ONE.or_none(),
            &[
                Mode::new(
                    &Effect::Fight(this(), target()),
                    &[TargetSpec::permanent(Filter::All(&[
                        creature(),
                        Filter::Not(&yours()),
                    ]))],
                ),
                Mode::new(
                    &destroy(target()),
                    &[TargetSpec::permanent(Filter::All(&[
                        land(),
                        Filter::HasNonManaActivatedAbility,
                    ]))],
                ),
            ],
        )),
    ])
    .card();
