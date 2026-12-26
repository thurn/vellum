// Generated from the card store by `just card header`: notes go below the end marker.
//! Giant Caterpillar {3}{G}
//! Creature — Insect, 3/3
//!
//! {G}, Sacrifice this creature: Create a 1/1 green Insect creature token with flying named
//! Butterfly at the beginning of the next end step.
// End of the generated card header.
// Provisional (unread 764c2e4c9618, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Giant Caterpillar
static BUTTERFLY: CardDef = Token::Butterfly.keywords(Keywords::FLYING).card();

pub static CARD: CardDef = Printed::GiantCaterpillar
    .abilities(&[
        Ability::activated(Cost::of(mana("{G}"), &[CostPart::SACRIFICE])).effect(&delay(1)),
        Ability::triggered(&Trigger::step(TurnStep::End, Players::EachPlayer).next())
            .effect(&create_tokens(you(), &BUTTERFLY, 1)),
    ])
    .card()
    .creating(&[&BUTTERFLY]);
