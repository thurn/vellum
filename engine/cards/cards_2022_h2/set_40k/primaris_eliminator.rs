// Generated from the card store by `just card header`: notes go below the end marker.
//! Primaris Eliminator {4}{B}
//! Creature — Astartes Warrior, 3/2
//!
//! When this creature enters, choose one —
//! • Executioner Round — Destroy target creature.
//! • Hyperfrag Round — Creatures target player controls get -2/-2 until end of turn.
// End of the generated card header.
// Provisional (unread bf112d12d18c, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PrimarisEliminator
    .abilities(&[
        Ability::triggered(&Trigger::ENTERS).choosing(&Modal::choose_one(&[
            Mode::new(&destroy(target()), &[TargetSpec::creature()])
                .costed(ManaCost::NONE, Some("Executioner Round")),
            Mode::new(
                &modify(
                    permanents_controlled_by(&target_player(), Filter::Types(Types::CREATURE)),
                    &[Modification::ModifyPt(-2, -2)],
                    Duration::EndOfTurn,
                ),
                &[TargetSpec::player()],
            )
            .costed(ManaCost::NONE, Some("Hyperfrag Round")),
        ])),
    ])
    .card();
