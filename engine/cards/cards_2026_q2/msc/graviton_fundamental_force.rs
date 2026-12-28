// Generated from the card store by `just card header`: notes go below the end marker.
//! Graviton, Fundamental Force {2}{U}
//! Legendary Creature — Human Villain, 3/3
//!
//! Whenever you draw your second card each turn, choose one —
//! • Target creature gains flying until end of turn. (It can't be blocked except by creatures with
//! flying or reach.)
//! • Tap target creature.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static FLIES: Effect = modify(
    target(),
    &[Modification::AddKeywords(Keywords::FLYING)],
    Duration::EndOfTurn,
);
static TAPS: Effect = Effect::Tap(target());
static CREATURE: [TargetSpec; 1] = [TargetSpec::creature()];
static MODES: Modal = Modal::choose_one(&[
    Mode::new(&FLIES, &CREATURE),
    Mode::new(&TAPS, &CREATURE),
]);

pub static CARD: CardDef = Printed::GravitonFundamentalForce
    .abilities(&[
        Ability::triggered(&const { Trigger::draws_nth(Players::You, 2) }).choosing(&MODES),
    ])
    .card();
