// Generated from the card store by `just card header`: notes go below the end marker.
//! Phial of Galadriel {3}
//! Legendary Artifact
//!
//! If you would draw a card while you have no cards in hand, draw two cards instead.
//! If you would gain life while you have 5 or less life, you gain twice that much life instead.
//! {T}: Add one mana of any color.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PhialOfGaladriel
    .abilities(&[
        Ability::replacing(&Replacement::draws(Players::You))
            .only_if(&Condition::Compare(
                Amount::Count(&hand_of(&Players::You)),
                Comparison::Equal,
                Amount::Fixed(0),
            ))
            .effect(&draw(you(), 2)),
        Ability::replacing(&Replacement::multiplies_life_gained(Players::You, 2)).only_if(
            &Condition::Compare(
                Amount::Life(Players::You),
                Comparison::AtMost,
                Amount::Fixed(5),
            ),
        ),
        Ability::tap_for_mana(ManaSet::any_color(1)),
    ])
    .card();
