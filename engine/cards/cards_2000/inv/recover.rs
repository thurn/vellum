// Generated from the card store by `just card header`: notes go below the end marker.
//! Recover {2}{B}
//! Sorcery
//!
//! Return target creature card from your graveyard to your hand.
//! Draw a card.
// End of the generated card header.
// Phase draft cc64c08b2af4: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Recover
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::GraveyardCard,
            Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
        ))
        .effect(&sequence(&[return_to_hand(target()), draw(you(), 1)]))])
    .card();
