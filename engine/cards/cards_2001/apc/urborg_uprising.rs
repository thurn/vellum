// Generated from the card store by `just card header`: notes go below the end marker.
//! Urborg Uprising {4}{B}
//! Sorcery
//!
//! Return up to two target creature cards from your graveyard to your hand.
//! Draw a card.
// End of the generated card header.
// Provisional (unread 632bd9f3c65f, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::UrborgUprising
    .abilities(&[Ability::spell()
        .target(&TargetSpec::up_to(
            2,
            TargetKind::GraveyardCard,
            Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
        ))
        .effect(&sequence(&[return_to_hand(target()), draw(you(), 1)]))])
    .card();
