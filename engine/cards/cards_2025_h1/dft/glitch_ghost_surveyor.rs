// Generated from the card store by `just card header`: notes go below the end marker.
//! Glitch Ghost Surveyor {2}{U}
//! Creature — Spirit Scout, 2/2
//!
//! Flying
//! Start your engines! (If you have no speed, it starts at 1. It increases once on each of your
//! turns when an opponent loses life. Max speed is 4.)
//! Max speed — {3}, Exile this card from your graveyard: Draw a card.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GlitchGhostSurveyor
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::start_your_engines(),
        Ability::max_speed(
            Ability::activated(Cost::of(mana("{3}"), &[CostPart::This(CostAction::Exile)]))
                .in_graveyard()
                .effect(&draw(you(), 1)),
        ),
    ])
    .card();
