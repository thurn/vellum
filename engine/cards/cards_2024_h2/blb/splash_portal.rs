// Generated from the card store by `just card header`: notes go below the end marker.
//! Splash Portal {U}
//! Sorcery
//!
//! Exile target creature you control, then return it to the battlefield under its owner's control.
//! If that creature is a Bird, Frog, Otter, or Rat, draw a card.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
pub static CARD: CardDef = Printed::SplashPortal
    .abilities(&[Ability::spell()
        .target(&TargetSpec::permanent(creature_you_control()))
        .effect(&sequence(&[
            exile(target()),
            return_to_battlefield(those()),
            if_then(
                Condition::Is(
                    those(),
                    Filter::AnyOf(&[
                        Filter::Subtype(Subtype::Bird),
                        Filter::Subtype(Subtype::Frog),
                        Filter::Subtype(Subtype::Otter),
                        Filter::Subtype(Subtype::Rat),
                    ]),
                ),
                &draw(you(), 1),
            ),
        ]))])
    .card();
