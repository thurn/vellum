// Generated from the card store by `just card header`: notes go below the end marker.
//! Transluminant {1}{G}
//! Creature — Dryad Shaman, 2/2
//!
//! {W}, Sacrifice this creature: Create a 1/1 white Spirit creature token with flying at the
//! beginning of the next end step.
// End of the generated card header.
// Provisional (unread d33e53e0ee7a, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Transluminant
static SPIRIT: CardDef = Token::SpiritTokenW11.keywords(Keywords::FLYING).card();

pub static CARD: CardDef = Printed::Transluminant
    .abilities(&[
        Ability::activated(Cost::of(mana("{W}"), &[CostPart::SACRIFICE])).effect(&delay(1)),
        Ability::triggered(&Trigger::step(TurnStep::End, Players::EachPlayer).next())
            .effect(&create_tokens(you(), &SPIRIT, 1)),
    ])
    .card()
    .creating(&[&SPIRIT]);
