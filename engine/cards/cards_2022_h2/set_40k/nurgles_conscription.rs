// Generated from the card store by `just card header`: notes go below the end marker.
//! Nurgle's Conscription {4}{B}
//! Instant
//!
//! Put target creature card from an opponent's graveyard onto the battlefield tapped under your
//! control, then exile that player's graveyard.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::NurglesConscription
    .abilities(&[Ability::spell()
        .target(&TargetSpec::graveyard_card(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Owned(&Players::EachOpponent),
        ])))
        .effect(&sequence(&[
            put_onto_battlefield(&PutOnto {
                tapped: true,
                ..onto_battlefield_under(target(), you())
            }),
            exile(cards_in(Zone::Graveyard, &owner_of(target()), Filter::Any)),
        ]))])
    .card();
