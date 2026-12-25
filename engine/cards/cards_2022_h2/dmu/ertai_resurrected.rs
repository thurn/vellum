// Generated from the card store by `just card header`: notes go below the end marker.
//! Ertai Resurrected {2}{U}{B}
//! Legendary Creature — Phyrexian Human Wizard, 3/2
//!
//! Flash
//! When Ertai Resurrected enters, choose up to one —
//! • Counter target spell, activated ability, or triggered ability. Its controller draws a card.
//! • Destroy another target creature or planeswalker. Its controller draws a card.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static MODAL: Modal = Modal::choose(
    ModeCount::up_to(&Amount::Fixed(1), 2),
    &[
        Mode::new(
            &sequence(&[counter(target()), draw(controller_of(target()), 1)]),
            &[TargetSpec::spell_or_ability()],
        ),
        Mode::new(
            &sequence(&[destroy(target()), draw(controller_of(target()), 1)]),
            &[TargetSpec::permanent(Filter::AnyOf(&[
                creature(),
                Filter::Types(Types::PLANESWALKER),
            ]))
            .other()],
        ),
    ],
);

pub static CARD: CardDef = Printed::ErtaiResurrected
    .keywords(Keywords::FLASH)
    .abilities(&[Ability::triggered(&Trigger::ENTERS).choosing(&MODAL)])
    .card();
