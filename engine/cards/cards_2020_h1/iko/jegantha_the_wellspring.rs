// Generated from the card store by `just card header`: notes go below the end marker.
//! Jegantha, the Wellspring {4}{R/G}
//! Legendary Creature — Elemental Elk, 5/5
//!
//! Companion — No card in your starting deck has more than one of the same mana symbol in its mana
//! cost. (If this card is your chosen companion, you may put it into your hand from outside the
//! game for {3} as a sorcery.)
//! {T}: Add {W}{U}{B}{R}{G}. This mana can't be spent to pay generic mana costs.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::JeganthaTheWellspring
    .abilities(&[
        Ability::companion_rule(&DeckRule::NoDuplicateManaSymbols),
        Ability::mana_of(
            Cost::TAP,
            &[
                Term::one(ManaColor::White),
                Term::one(ManaColor::Blue),
                Term::one(ManaColor::Black),
                Term::one(ManaColor::Red),
                Term::one(ManaColor::Green),
            ],
        )
        .spent_only(&ManaRestriction::NO_GENERIC),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
