// Generated from the card store by `just card header`: notes go below the end marker.
//! Drana's Chosen {3}{B}
//! Creature — Vampire Shaman Ally, 2/2
//!
//! Cohort — {T}, Tap an untapped Ally you control: Create a tapped 2/2 black Zombie creature token.
// End of the generated card header.
// Provisional (unread f0d3ab9c8be0, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Drana's Chosen
use vellum_card::cost::{Chosen, Measure};
static ZOMBIE: CardDef = Token::ZombieTokenB22.card();

pub static CARD: CardDef = Printed::DranasChosen
    .abilities(&[Ability::activated(Cost::of_parts(&[
        CostPart::TAP,
        CostPart::Chosen(
            CostAction::Tap,
            Chosen {
                zone: Zone::Battlefield,
                filter: Filter::All(&[
                    Filter::Subtype(Subtype::Ally),
                    Filter::Whose(&Players::You),
                ]),
                other: false,
                measure: Measure::Count(1),
            },
        ),
    ]))
    .effect(&create_tapped_tokens(you(), &ZOMBIE, 1))])
    .flavor_words(&[FlavorWord::new(0, "Cohort")])
    .card()
    .creating(&[&ZOMBIE]);
