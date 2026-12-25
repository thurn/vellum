// Generated from the card store by `just card header`: notes go below the end marker.
//! Skirsdag High Priest {1}{B}
//! Creature — Human Cleric, 1/2
//!
//! Morbid — {T}, Tap two untapped creatures you control: Create a 5/5 black Demon creature token
//! with flying. Activate only if a creature died this turn.
// End of the generated card header.
// Provisional (unread 63711364da3d, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Skirsdag High Priest
use vellum_card::cost::{Chosen, Measure};
static DEMON: CardDef = Token::DemonToken.keywords(Keywords::FLYING).card();

pub static CARD: CardDef = Printed::SkirsdagHighPriest
    .abilities(&[Ability::activated(Cost::of_parts(&[
        CostPart::TAP,
        CostPart::Chosen(
            CostAction::Tap,
            Chosen {
                zone: Zone::Battlefield,
                filter: Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Whose(&Players::You),
                ]),
                other: false,
                measure: Measure::Count(2),
            },
        ),
    ]))
    .only_if(&Condition::Compare(
        Amount::Tally(Players::EachPlayer, Tally::CreaturesDied, Span::ThisTurn),
        Comparison::AtLeast,
        Amount::Fixed(1),
    ))
    .effect(&create_tokens(you(), &DEMON, 1))])
    .flavor_words(&[FlavorWord::new(0, "Morbid")])
    .card()
    .creating(&[&DEMON]);
