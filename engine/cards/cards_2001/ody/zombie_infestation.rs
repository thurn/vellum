// Generated from the card store by `just card header`: notes go below the end marker.
//! Zombie Infestation {1}{B}
//! Enchantment
//!
//! Discard two cards: Create a 2/2 black Zombie creature token.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Zombie Infestation
static ZOMBIE: CardDef = Token::ZombieToken.card();

pub static CARD: CardDef = Printed::ZombieInfestation
    .abilities(&[Ability::activated(Cost::of_parts(&[CostPart::Chosen(
        CostAction::Discard,
        Chosen {
            zone: Zone::Hand,
            filter: Filter::Any,
            other: false,
            measure: Measure::Count(2),
        },
    )]))
    .effect(&create_tokens(you(), &ZOMBIE, 1))])
    .card()
    .creating(&[&ZOMBIE]);
