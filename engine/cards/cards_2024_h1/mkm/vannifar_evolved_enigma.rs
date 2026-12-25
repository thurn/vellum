// Generated from the card store by `just card header`: notes go below the end marker.
//! Vannifar, Evolved Enigma {2}{G}{U}
//! Legendary Creature — Elf Ooze Wizard, 3/4
//!
//! At the beginning of combat on your turn, choose one —
//! • Cloak a card from your hand. (Put it onto the battlefield face down as a 2/2 creature with
//! ward {2}. Turn it face up any time for its mana cost if it's a creature card.)
//! • Put a +1/+1 counter on each colorless creature you control.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static MODES: Modal = Modal::choose_one(&[
    Mode::new(
        &sequence(&[
            choose(
                you(),
                hand_of(&Players::You),
                Prompt::new(Purpose::Choose).most(1),
            ),
            Effect::cloak(those()),
        ]),
        &[],
    ),
    Mode::new(
        &add_counters(
            permanents(Filter::All(&[
                creature(),
                Filter::Whose(&Players::You),
                Filter::Colorless,
            ])),
            CounterKind::PlusOne,
            1,
        ),
        &[],
    ),
]);

pub static CARD: CardDef = Printed::VannifarEvolvedEnigma
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::BeginningOfCombat, you())).choosing(&MODES),
    ])
    .card();
