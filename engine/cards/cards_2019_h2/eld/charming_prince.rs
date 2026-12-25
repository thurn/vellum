// Generated from the card store by `just card header`: notes go below the end marker.
//! Charming Prince {1}{W}
//! Creature — Human Noble, 2/2
//!
//! When this creature enters, choose one —
//! • Scry 2.
//! • You gain 3 life.
//! • Exile another target creature you own. Return it to the battlefield under your control at the
//! beginning of the next end step.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static MODES: Modal = Modal::choose_one(&[
    Mode::new(&scry(you(), 2), &[]),
    Mode::new(&gain_life(you(), 3), &[]),
    Mode::new(
        &sequence(&[exile(target()), delay_with(1, those())]),
        &[TargetSpec::permanent(Filter::All(&[creature(), Filter::Owned(&Players::You)])).other()],
    ),
]);

pub static CARD: CardDef = Printed::CharmingPrince
    .abilities(&[
        Ability::triggered(&Trigger::ENTERS).choosing(&MODES),
        Ability::triggered(&Trigger::step(TurnStep::End, Players::EachPlayer).next()).effect(
            &put_onto_battlefield(&PutOnto {
                objects: carried_object(),
                under: Some(Players::You),
                tapped: false,
                linked: false,
                attacking: None,
                counters: &[],
                changed: &[],
                attacking_if: None,
                counters_if: None,
            }),
        ),
    ])
    .card();
