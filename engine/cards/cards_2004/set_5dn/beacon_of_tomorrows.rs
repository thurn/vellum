// Generated from the card store by `just card header`: notes go below the end marker.
//! Beacon of Tomorrows {6}{U}{U}
//! Sorcery
//!
//! Target player takes an extra turn after this one. Shuffle Beacon of Tomorrows into its owner's
//! library.
// End of the generated card header.
// Provisional (unread 3f1652716172, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BeaconOfTomorrows
    .abilities(&[Ability::spell()
        .target(&TargetSpec::player())
        .effect(&sequence(&[
            extra_turn(target_player()),
            shuffle_into(Players::OwnerOf(this()), this()),
        ]))])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::It)])])
    .card();
