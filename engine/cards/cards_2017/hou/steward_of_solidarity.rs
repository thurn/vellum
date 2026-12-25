// Generated from the card store by `just card header`: notes go below the end marker.
//! Steward of Solidarity {1}{W}
//! Creature — Human Warrior, 2/2
//!
//! {T}, Exert this creature: Create a 1/1 white Warrior creature token with vigilance. (An exerted
//! creature won't untap during your next untap step.)
// End of the generated card header.
// Provisional (unread bcfd6a64021f, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Steward of Solidarity
static WARRIOR: CardDef = Token::WarriorToken.keywords(Keywords::VIGILANCE).card();

pub static CARD: CardDef = Printed::StewardOfSolidarity
    .abilities(&[
        Ability::activated(Cost::of_parts(&[CostPart::TAP, CostPart::EXERT]))
            .effect(&create_tokens(you(), &WARRIOR, 1)),
    ])
    .card()
    .creating(&[&WARRIOR]);
