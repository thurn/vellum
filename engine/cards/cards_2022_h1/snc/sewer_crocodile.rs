// Generated from the card store by `just card header`: notes go below the end marker.
//! Sewer Crocodile {5}{U}
//! Creature — Crocodile, 4/6
//!
//! {3}{U}: This creature can't be blocked this turn. This ability costs {3} less to activate if
//! there are five or more mana values among cards in your graveyard.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const GRAVEYARD: Objects = cards_in(Zone::Graveyard, &Players::You, Filter::Any);

pub static CARD: CardDef = Printed::SewerCrocodile
    .abilities(&[Ability::activated(Cost::mana(mana("{3}{U}")))
        .costs_less_by(&Amount::If {
            condition: &Condition::Compare(
                Amount::Distinct(Quality::ManaValue, &GRAVEYARD),
                Comparison::AtLeast,
                Amount::Fixed(5),
            ),
            then: &Amount::Fixed(3),
            otherwise: &Amount::Fixed(0),
        })
        .effect(&change_rule(
            &RuleChange {
                players: Players::You,
                what: Governed::BeBlocked(this()),
                when: When::AsUsual,
            },
            Duration::EndOfTurn,
        ))])
    .card();
