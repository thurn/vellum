// Generated from the card store by `just card header`: notes go below the end marker.
//! Groffskithur {5}{G}
//! Creature — Beast, 3/3
//!
//! Whenever this creature becomes blocked, you may return target card named Groffskithur from your
//! graveyard to your hand.
// End of the generated card header.
// Provisional (unread 4d3be390dcd1, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Groffskithur
    .abilities(&[Ability::triggered(&Trigger::BECOMES_BLOCKED)
        .target(&TargetSpec::one(
            TargetKind::GraveyardCard,
            Filter::All(&[Filter::Named("Groffskithur"), Filter::Owned(&Players::You)]),
        ))
        .effect(&may(you(), &return_to_hand(target())))])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::Name)])])
    .card();
