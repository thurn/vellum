// Generated from the card store by `just card header`: notes go below the end marker.
//! Witness the Future {2}{U}
//! Sorcery
//!
//! Target player shuffles up to four target cards from their graveyard into their library. You look
//! at the top four cards of your library, then put one of those cards into your hand and the rest
//! on the bottom of your library in a random order.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::WitnessTheFuture
    .abilities(&[Ability::spell()
        .targeting(&[
            TargetSpec::player(),
            TargetSpec::up_to(4, TargetKind::GraveyardCard, Filter::Any).owned_by_target(0),
        ])
        .effect(&sequence(&[
            shuffle_into(target_player(), nth_target(1)),
            dig(you(), 4, taken_into_hand(1), LibraryOrder::Random),
        ]))])
    .wordings(&[Wording::of(0)
        .says_you_at(&[1])
        .joined(&[Join::Stop, Join::Then])
        .refers(&[(0, Reference::That(ReferenceNoun::Card))])])
    .card();
