// Generated from the card store by `just card header`: notes go below the end marker.
//! Adverse Conditions {3}{U}
//! Instant
//!
//! Devoid (This card has no color.)
//! Tap up to two target creatures. Those creatures don't untap during their controller's next untap
//! step. Create a 1/1 colorless Eldrazi Scion creature token. It has "Sacrifice this token: Add
//! {C}."
// End of the generated card header.
// Provisional (unread 70d3c6970bc1, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::ELDRAZI_SCION;

pub static CARD: CardDef = Printed::AdverseConditions
    .keywords(Keywords::DEVOID)
    .abilities(&[Ability::spell()
        .target(&TargetSpec::up_to(
            2,
            TargetKind::Permanent,
            Filter::Types(Types::CREATURE),
        ))
        .effect(&sequence(&[
            Effect::Tap(target()),
            skip_next_untap(target()),
            create_tokens(you(), &ELDRAZI_SCION, 1),
        ]))])
    .card()
    .creating(&[&ELDRAZI_SCION]);
