// Generated from the card store by `just card header`: notes go below the end marker.
//! Mesmeric Orb {2}
//! Artifact
//!
//! Whenever a permanent becomes untapped, that permanent's controller mills a card.
// End of the generated card header.
// Provisional (unread df5dc314746f, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MesmericOrb
    .abilities(&[Ability::triggered(
        &const { Trigger::becomes_untapped(vellum_card::Subject::A(Filter::Any)) },
    )
    .effect(&mill(controller_of(that_card()), 1))])
    .wordings(&[Wording::of(0).refers(&[(0, Reference::That(ReferenceNoun::Permanent))])])
    .card();
