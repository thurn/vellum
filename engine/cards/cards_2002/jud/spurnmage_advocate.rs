// Generated from the card store by `just card header`: notes go below the end marker.
//! Spurnmage Advocate {W}
//! Creature — Human Nomad, 1/1
//!
//! {T}: Return two target cards from an opponent's graveyard to their hand. Destroy target
//! attacking creature.
// End of the generated card header.
// Provisional (unread 80c6885c8206, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SpurnmageAdvocate
    .abilities(&[Ability::activated(Cost::TAP)
        .targeting(&[
            TargetSpec::exactly(
                2,
                TargetKind::GraveyardCard,
                Filter::Owned(&Players::EachOpponent),
            ),
            TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[Filter::Types(Types::CREATURE), Filter::Attacking]),
            ),
        ])
        .effect(&sequence(&[
            return_to_hand(target()),
            destroy(nth_target(1)),
        ]))])
    .card();
