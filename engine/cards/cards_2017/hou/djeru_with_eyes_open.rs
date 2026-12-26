// Generated from the card store by `just card header`: notes go below the end marker.
//! Djeru, With Eyes Open {3}{W}{W}
//! Legendary Creature — Human Warrior, 4/3
//!
//! Vigilance
//! When Djeru enters, you may search your library for a planeswalker card, reveal it, put it into
//! your hand, then shuffle.
//! If a source would deal damage to a planeswalker you control, prevent 1 of that damage.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DjeruWithEyesOpen
    .keywords(Keywords::VIGILANCE)
    .abilities(&[
        when_enters(&may(
            you(),
            &search(
                you(),
                Filter::Types(Types::PLANESWALKER),
                Found::RevealToHand,
            ),
        )),
        Ability::replacing(&Replacement::prevents_some_damage(
            &DamageMatch {
                to: Some(Recipients::Permanents(permanents(Filter::All(&[
                    Filter::Types(Types::PLANESWALKER),
                    Filter::Whose(&Players::You),
                ])))),
                ..DamageMatch::ANY
            },
            1,
        )),
    ])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::It), (2, Reference::It)])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
