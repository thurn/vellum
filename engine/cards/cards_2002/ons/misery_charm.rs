// Generated from the card store by `just card header`: notes go below the end marker.
//! Misery Charm {B}
//! Instant
//!
//! Choose one —
//! • Destroy target Cleric.
//! • Return target Cleric card from your graveyard to your hand.
//! • Target player loses 2 life.
// End of the generated card header.
// Phase draft 6c7941758796: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MiseryCharm
    .abilities(&[Ability::modal(&Modal::choose_one(&[
        Mode::new(
            &destroy(target()),
            &[TargetSpec::one(
                TargetKind::Permanent,
                Filter::Subtype(Subtype::Cleric),
            )],
        ),
        Mode::new(
            &return_to_hand(target()),
            &[TargetSpec::one(
                TargetKind::GraveyardCard,
                Filter::All(&[
                    Filter::Subtype(Subtype::Cleric),
                    Filter::Whose(&Players::You),
                ]),
            )],
        ),
        Mode::new(&lose_life(target_player(), 2), &[TargetSpec::player()]),
    ]))])
    .card();
