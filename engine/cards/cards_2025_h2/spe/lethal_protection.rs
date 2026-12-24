// Generated from the card store by `just card header`: notes go below the end marker.
//! Lethal Protection {3}{B}
//! Sorcery
//!
//! Destroy target creature. Return up to one target creature card from your graveyard to your hand.
// End of the generated card header.
// Phase draft e6c842b56083: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::LethalProtection
    .abilities(&[Ability::spell()
        .targeting(&[
            TargetSpec::creature(),
            TargetSpec::up_to_one(
                TargetKind::GraveyardCard,
                Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
            ),
        ])
        .effect(&sequence(&[
            destroy(target()),
            return_to_hand(nth_target(1)),
        ]))])
    .card();
