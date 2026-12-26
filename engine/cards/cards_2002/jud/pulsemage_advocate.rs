// Generated from the card store by `just card header`: notes go below the end marker.
//! Pulsemage Advocate {2}{W}
//! Creature — Human Cleric, 1/3
//!
//! {T}: Return three target cards from an opponent's graveyard to their hand. Return target
//! creature card from your graveyard to the battlefield.
// End of the generated card header.
// Provisional (unread 78a87b64fae9, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PulsemageAdvocate
    .abilities(&[Ability::activated(Cost::TAP)
        .targeting(&[
            TargetSpec::exactly(
                3,
                TargetKind::GraveyardCard,
                Filter::Owned(&Players::EachOpponent),
            ),
            TargetSpec::one(
                TargetKind::GraveyardCard,
                Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
            ),
        ])
        .effect(&sequence(&[
            return_to_hand(target()),
            return_to_battlefield(nth_target(1)),
        ]))])
    .card();
