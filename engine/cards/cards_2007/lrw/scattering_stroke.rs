// Generated from the card store by `just card header`: notes go below the end marker.
//! Scattering Stroke {2}{U}{U}
//! Instant
//!
//! Counter target spell. Clash with an opponent. If you win, at the beginning of your next main
//! phase, you may add an amount of {C} equal to that spell's mana value. (Each clashing player
//! reveals the top card of their library, then puts that card on their choice of the top or bottom.
//! A player wins if their card had a greater mana value.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ScatteringStroke
    .abilities(&[
        Ability::spell()
            .target(&TargetSpec::spell())
            .effect(&sequence(&[
                counter(target()),
                clash_with_an_opponent(),
                if_then(
                    if_you_win_the_clash(),
                    &delay_carrying(1, Amount::ManaValue(target())),
                ),
            ])),
        Ability::triggered(&Trigger::main_phase(Players::You).next()).effect(&may(
            you(),
            &add_mana_of_kind(you(), ManaColor::Colorless, carried()),
        )),
    ])
    .wordings(&[Wording::of(0).refers(&[(0, Reference::That(ReferenceNoun::Spell))])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
