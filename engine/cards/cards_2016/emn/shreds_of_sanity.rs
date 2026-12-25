// Generated from the card store by `just card header`: notes go below the end marker.
//! Shreds of Sanity {2}{R}
//! Sorcery
//!
//! Return up to one target instant card and up to one target sorcery card from your graveyard to
//! your hand, then discard a card. Exile Shreds of Sanity.
// End of the generated card header.
// Provisional (unread a513b44583c7, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ShredsOfSanity
    .abilities(&[Ability::spell()
        .targeting(&[
            TargetSpec::up_to_one(
                TargetKind::GraveyardCard,
                Filter::All(&[Filter::Types(Types::INSTANT), Filter::Whose(&Players::You)]),
            ),
            TargetSpec::up_to_one(
                TargetKind::GraveyardCard,
                Filter::All(&[Filter::Types(Types::SORCERY), Filter::Whose(&Players::You)]),
            ),
        ])
        .effect(&sequence(&[
            return_to_hand(Objects::And(&target(), &nth_target(1))),
            discard(you(), 1),
            exile(this()),
        ]))])
    .wordings(&[Wording::of(0).joined(&[Join::Then, Join::Stop])])
    .card();
