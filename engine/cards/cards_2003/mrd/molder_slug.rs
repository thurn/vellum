// Generated from the card store by `just card header`: notes go below the end marker.
//! Molder Slug {3}{G}{G}
//! Creature — Slug Beast, 4/6
//!
//! At the beginning of each player's upkeep, that player sacrifices an artifact of their choice.
// End of the generated card header.
// Provisional (unread 181976368512, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MolderSlug
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::EachPlayer)).effect(
            &sacrifice_chosen(that_player(), Filter::Types(Types::ARTIFACT), 1),
        ),
    ])
    .card();
