// Generated from the card store by `just card header`: notes go below the end marker.
//! Grip of Amnesia {1}{U}
//! Instant
//!
//! Counter target spell unless its controller exiles all cards from their graveyard.
//! Draw a card.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static THEIR_GRAVEYARD: Objects = cards_in(Zone::Graveyard, &controller_of(target()), Filter::Any);

/// A player with an empty graveyard can exile all of its cards by doing nothing, so the spell
/// is countered only while a card is left there.
pub static CARD: CardDef = Printed::GripOfAmnesia
    .abilities(&[Ability::spell()
        .target(&TargetSpec::spell())
        .effect(&sequence(&[
            may(its_controller(), &exile(THEIR_GRAVEYARD)),
            if_then(
                Condition::All(&[Condition::Not(&Condition::Did), exists(&THEIR_GRAVEYARD)]),
                &counter(target()),
            ),
            draw(you(), 1),
        ]))])
    .card();
