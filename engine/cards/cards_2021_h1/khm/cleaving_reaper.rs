// Generated from the card store by `just card header`: notes go below the end marker.
//! Cleaving Reaper {3}{B}{B}
//! Creature — Angel Berserker, 5/3
//!
//! Flying, trample
//! Pay 3 life: Return this card from your graveyard to your hand. Activate only if you had an Angel
//! or Berserker enter the battlefield under your control this turn.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CleavingReaper
    .keywords(Keywords::FLYING.union(Keywords::TRAMPLE))
    .abilities(&[Ability::activated(Cost::of_parts(&[CostPart::Life(3)]))
        .only_if(&Condition::Compare(
            Amount::Tally(
                Players::You,
                Tally::EnteredMatching(&Filter::AnyOf(&[
                    Filter::Subtype(Subtype::Angel),
                    Filter::Subtype(Subtype::Berserker),
                ])),
                Span::ThisTurn,
            ),
            Comparison::AtLeast,
            Amount::Fixed(1),
        ))
        .in_graveyard()
        .effect(&return_to_hand(this()))])
    .card();
