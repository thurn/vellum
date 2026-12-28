// Generated from the card store by `just card header`: notes go below the end marker.
//! Splinter & Leo, Father & Son {2}{W}
//! Legendary Creature — Mutant Ninja Rat Turtle, 2/2
//!
//! When Splinter & Leo enter, choose one or both. Each mode must target a different player.
//! • Target player creates a 2/2 red Mutant creature token.
//! • Put a +1/+1 counter on each other creature target player controls.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static MUTANT: CardDef = Token::MutantToken.card();

static MODES: Modal = Modal::choose(
    ModeCount::range(1, 2),
    &[
        Mode::new(
            &create_tokens(target_player(), &MUTANT, 1),
            &[TargetSpec::player()],
        ),
        Mode::new(
            &add_counters(
                Objects::Other(&permanents_controlled_by(&target_player(), creature())),
                CounterKind::PlusOne,
                1,
            ),
            &[TargetSpec::player()],
        ),
    ],
)
.distinct_targets();

pub static CARD: CardDef = Printed::SplinterLeoFatherSon
    .abilities(&[Ability::triggered(&Trigger::ENTERS).choosing(&MODES)])
    .card()
    .creating(&[&MUTANT]);
