// Generated from the card store by `just card header`: notes go below the end marker.
//! Unnerving Grasp {2}{U}
//! Sorcery
//!
//! Return up to one target nonland permanent to its owner's hand. Manifest dread. (Look at the top
//! two cards of your library. Put one onto the battlefield face down as a 2/2 creature and the
//! other into your graveyard. Turn it face up any time for its mana cost if it's a creature card.)
// End of the generated card header.
// Phase draft 50c7c3f0059c: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::UnnervingGrasp
    .abilities(&[Ability::spell()
        .target(&TargetSpec::up_to_one(
            TargetKind::Permanent,
            Filter::Not(&Filter::Types(Types::LAND)),
        ))
        .effect(&sequence(&[
            return_to_hand(target()),
            manifest_dread(you()),
        ]))])
    .card();
