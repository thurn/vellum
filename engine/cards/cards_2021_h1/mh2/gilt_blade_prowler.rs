// Generated from the card store by `just card header`: notes go below the end marker.
//! Gilt-Blade Prowler {2}{B}
//! Creature — Human Rogue, 2/3
//!
//! {1}, {T}, Pay 1 life: Draw a card. Activate only if you've discarded a card this turn.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GiltBladeProwler
    .abilities(&[
        Ability::activated(Cost::of(mana("{1}"), &[CostPart::TAP, CostPart::Life(1)]))
            .only_if(&Condition::Compare(
                Amount::Tally(Players::You, Tally::CardsDiscarded, Span::ThisTurn),
                Comparison::AtLeast,
                Amount::Fixed(1),
            ))
            .effect(&draw(you(), 1)),
    ])
    .card();
