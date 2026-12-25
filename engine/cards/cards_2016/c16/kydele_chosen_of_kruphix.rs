// Generated from the card store by `just card header`: notes go below the end marker.
//! Kydele, Chosen of Kruphix {2}{G}{U}
//! Legendary Creature — Human Wizard, 2/3
//!
//! {T}: Add {C} for each card you've drawn this turn.
//! Partner (You can have two commanders if both have partner.)
// End of the generated card header.
// Provisional (unread 018d147ab777, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::KydeleChosenOfKruphix
    .abilities(&[
        Ability::mana_of(
            Cost::TAP,
            &[Term::counted(
                ManaColor::Colorless,
                Amount::Tally(Players::You, Tally::CardsDrawn, Span::ThisTurn),
            )],
        ),
        Ability::commander_keyword(CommanderKeyword::Partner),
    ])
    .card();
