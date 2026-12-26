// Generated from the card store by `just card header`: notes go below the end marker.
//! Rooting Moloch {4}{R}
//! Creature — Lizard, 4/4
//!
//! When this creature enters, exile target card with a cycling ability from your graveyard. Until
//! the end of your next turn, you may play that card.
//! Cycling {2} ({2}, Discard this card: Draw a card.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RootingMoloch
    .abilities(&[
        when_enters(&sequence(&[
            exile(target()),
            permit_cast(
                you(),
                those(),
                Duration::EndOfYourNextTurn,
                CastTerms::PLAIN.played(),
            ),
        ]))
        .target(&TargetSpec::graveyard_card(Filter::All(&[
            Filter::HasCycling,
            Filter::Whose(&Players::You),
        ]))),
        Ability::cycling(mana("{2}")),
    ])
    .card();
