// Generated from the card store by `just card header`: notes go below the end marker.
//! Brought Back {W}{W}
//! Instant
//!
//! Choose up to two target permanent cards in your graveyard that were put there from the
//! battlefield this turn. Return them to the battlefield tapped.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static TAPPED: PutOnto = PutOnto {
    objects: target(),
    under: None,
    tapped: true,
    linked: false,
    attacking: None,
    counters: &[],
    changed: &[],
    attacking_if: None,
    counters_if: None,
};

pub static CARD: CardDef = Printed::BroughtBack
    .abilities(&[Ability::spell()
        .target(&TargetSpec::up_to(
            2,
            TargetKind::GraveyardCard,
            Filter::All(&[
                Filter::Types(Types::PERMANENT),
                Filter::Whose(&Players::You),
                Filter::PutIntoGraveyardThisTurn {
                    from: Some(Zone::Battlefield),
                },
            ]),
        ))
        .effect(&put_onto_battlefield(&TAPPED))])
    .card();
