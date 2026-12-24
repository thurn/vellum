// Generated from the card store by `just card header`: notes go below the end marker.
//! Recover {2}{B}
//! Sorcery
//!
//! Return target creature card from your graveyard to your hand.
//! Draw a card.
// End of the generated card header.
// Provisional (unread cc64c08b2af4, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Recover
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::GraveyardCard,
            Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
        ))
        .effect(&sequence(&[return_to_hand(target()), draw(you(), 1)]))])
    .card();
