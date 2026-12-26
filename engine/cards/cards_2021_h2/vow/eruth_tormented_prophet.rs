// Generated from the card store by `just card header`: notes go below the end marker.
//! Eruth, Tormented Prophet {1}{U}{R}
//! Legendary Creature — Human Wizard, 2/4
//!
//! If you would draw a card, exile the top two cards of your library instead. You may play those
//! cards this turn.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::EruthTormentedProphet
    .abilities(&[
        Ability::replacing(&Replacement::draws(Players::You)).effect(&sequence(&[
            exile(top_of_library(&you(), 2)),
            permit_cast(
                you(),
                those(),
                Duration::EndOfTurn,
                CastTerms::PLAIN.played().worded_this_turn(),
            ),
        ])),
    ])
    .card();
