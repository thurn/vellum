// Generated from the card store by `just card header`: notes go below the end marker.
//! Abstruse Interference {2}{U}
//! Instant
//!
//! Devoid (This card has no color.)
//! Counter target spell unless its controller pays {1}. You create a 1/1 colorless Eldrazi Scion
//! creature token. It has "Sacrifice this token: Add {C}." ({C} represents colorless mana.)
// End of the generated card header.
// Provisional (unread f19c46fecb6a, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::ELDRAZI_SCION;

pub static CARD: CardDef = Printed::AbstruseInterference
    .keywords(Keywords::DEVOID)
    .abilities(&[Ability::spell()
        .target(&TargetSpec::spell())
        .effect(&sequence(&[
            unless_its_controller_pays(&counter(target()), mana("{1}")),
            create_tokens(you(), &ELDRAZI_SCION, 1),
        ]))])
    .wordings(&[Wording::of(0)
        .says_you_at(&[1])
        .joined(&[Join::Stop, Join::Stop])
        .refers(&[(0, Reference::It)])])
    .card()
    .creating(&[&ELDRAZI_SCION]);
