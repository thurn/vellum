// Generated from the card store by `just card header`: notes go below the end marker.
//! Dreampod Druid {1}{G}
//! Creature — Human Druid, 2/2
//!
//! At the beginning of each upkeep, if this creature is enchanted, create a 1/1 green Saproling
//! creature token.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Dreampod Druid

static SAPROLING: CardDef = Token::SaprolingToken.card();

pub static CARD: CardDef = Printed::DreampodDruid
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::EachPlayer))
            .only_if(&Condition::Is(this(), Filter::Enchanted { ours: false }))
            .effect(&create_tokens(you(), &SAPROLING, 1)),
    ])
    .card()
    .creating(&[&SAPROLING]);
