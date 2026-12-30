// Generated from the card store by `just card header`: notes go below the end marker.
//! Lavinia, Foil to Conspiracy {1}{W/U}{W/U}
//! Legendary Creature — Human Detective, 2/3
//!
//! Vigilance
//! Whenever you cast your second spell each turn, investigate. (Create a Clue token. It's an
//! artifact with "{2}, Sacrifice this token: Draw a card.")
//! {T}: Add {C}{C}. Activate only during an opponent's turn.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::investigate;

pub static CARD: CardDef = Printed::LaviniaFoilToConspiracy
    .keywords(Keywords::VIGILANCE)
    .abilities(&[
        Ability::triggered(
            &Trigger::casts(Players::You, Filter::Any).numbered(CastNumber::ByCaster(2)),
        )
        .effect(&investigate()),
        Ability::tap_for_mana(ManaSet::of(ManaColor::Colorless, 2))
            .only_if(&Condition::Not(&Condition::TurnOf(Players::You))),
    ])
    .card()
    .creating(&[&crate::tokens::CLUE]);
