// Generated from the card store by `just card header`: notes go below the end marker.
//! Fixer, Techno Terror {1}{B}
//! Legendary Creature — Human Artificer Villain, 2/1
//!
//! {T}, Pay 2 life: Draw a card. Activate only if an artifact entered the battlefield under your
//! control this turn.
// End of the generated card header.
// Provisional (unread 3cc838c61ee6, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FixerTechnoTerror
    .abilities(&[
        Ability::activated(Cost::of_parts(&[CostPart::TAP, CostPart::Life(2)]))
            .only_if(&Condition::Compare(
                Amount::Tally(Players::You, Tally::ArtifactsEntered, Span::ThisTurn),
                Comparison::AtLeast,
                Amount::Fixed(1),
            ))
            .effect(&draw(you(), 1)),
    ])
    .card();
