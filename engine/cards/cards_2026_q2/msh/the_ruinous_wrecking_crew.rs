// Generated from the card store by `just card header`: notes go below the end marker.
//! The Ruinous Wrecking Crew {X}{B}{R}
//! Legendary Creature — Human Villain, 2/2
//!
//! The Ruinous Wrecking Crew enters with X +1/+1 counters on it.
//! When The Ruinous Wrecking Crew enters, choose up to X —
//! • Discard a card, then draw a card.
//! • Target opponent loses 2 life.
//! • Destroy target token.
//! • Each player sacrifices a creature of their choice.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static CREW_MODES: Modal = Modal::choose(
    ModeCount::up_to(&Amount::X, 4),
    &[
        Mode::new(&sequence(&[discard(you(), 1), draw(you(), 1)]), &[]),
        Mode::new(&lose_life(target_player(), 2), &[TargetSpec::opponent()]),
        Mode::new(
            &destroy(target()),
            &[TargetSpec::one(TargetKind::Permanent, Filter::Token)],
        ),
        Mode::new(&sacrifice_chosen(each_player(), creature(), 1), &[]),
    ],
);

pub static CARD: CardDef = Printed::TheRuinousWreckingCrew
    .abilities(&[
        Ability::replacing(&Replacement::enters_with_counters(
            CounterKind::PlusOne,
            &Amount::X,
        )),
        Ability::triggered(&Trigger::ENTERS).choosing(&CREW_MODES),
    ])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::It)])])
    .card();
