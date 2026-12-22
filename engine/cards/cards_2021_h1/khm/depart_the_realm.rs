// Generated from the card store by `just card header`: notes go below the end marker.
//! Depart the Realm {1}{U}
//! Instant
//!
//! Return target nonland permanent to its owner's hand.
//! Foretell {U} (During your turn, you may pay {2} and exile this card from your hand face down.
//! Cast it on a later turn for its foretell cost.)
// End of the generated card header.
// Phase draft da1a207e6c0d: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DepartTheRealm
    .abilities(&[
        Ability::spell()
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::Not(&Filter::Types(Types::LAND)),
            ))
            .effect(&return_to_hand(target())),
        Ability::foretell(),
    ])
    .casting(&[CastingOption::Foretell(mana("{U}"))])
    .card();
