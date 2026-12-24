// Generated from the card store by `just card header`: notes go below the end marker.
//! Sela, Tal Shiar Paradox {3}{B}
//! Legendary Creature — Romulan Human Rogue, 3/3
//!
//! Whenever Sela attacks, exile up to one target card from a graveyard.
//! Whenever one or more cards leave your graveyard, create a tapped 2/2 black Romulan creature
//! token.
// End of the generated card header.
// Provisional (unread a36c71619fc4, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Sela, Tal Shiar Paradox
static ROMULAN: CardDef = Token::RomulanToken.card();

pub static CARD: CardDef = Printed::SelaTalShiarParadox
    .abilities(&[
        Ability::triggered(&Trigger::ATTACKS)
            .target(&TargetSpec::up_to_one(
                TargetKind::GraveyardCard,
                Filter::Any,
            ))
            .effect(&exile(target())),
        Ability::triggered(
            &const { Trigger::leaves_graveyard(Players::You, Filter::Any).batched() },
        )
        .effect(&create_tapped_tokens(you(), &ROMULAN, 1)),
    ])
    .card()
    .creating(&[&ROMULAN]);
