// Generated from the card store by `just card header`: notes go below the end marker.
//! Vein Ripper {3}{B}{B}{B}
//! Creature — Vampire Assassin, 6/5
//!
//! Flying
//! Ward—Sacrifice a creature.
//! Whenever a creature dies, target opponent loses 2 life and you gain 2 life.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::{Subject, TriggerEvent};

static A_CREATURE: Trigger = Trigger::of(TriggerEvent::Dies, Subject::A(creature()));

pub static CARD: CardDef = Printed::VeinRipper
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::ward(Cost::of_parts(&[CostPart::sacrifice(creature())])),
        Ability::triggered(&A_CREATURE)
            .target(&TargetSpec::opponent())
            .effect(&sequence(&[
                lose_life(target_player(), 2),
                gain_life(you(), 2),
            ])),
    ])
    .wordings(&[Wording::of(1).joined(&[Join::And])])
    .card();
