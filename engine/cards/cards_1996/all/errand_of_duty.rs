// Generated from the card store by `just card header`: notes go below the end marker.
//! Errand of Duty {1}{W}
//! Instant
//!
//! Create a 1/1 white Knight creature token with banding. (Any creatures with banding, and up to
//! one without, can attack in a band. Bands are blocked as a group. If any creatures with banding
//! you control are blocking or being blocked by a creature, you divide that creature's combat
//! damage, not its controller, among any of the creatures it's being blocked by or is blocking.)
// End of the generated card header.
// Provisional (unread 3835f1e0610b, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
static KNIGHT: CardDef = unprinted_token(
    "Knight Token",
    Supertypes::NONE,
    Types::CREATURE,
    Subtypes::of(&[Subtype::Knight]),
    Colors::WHITE,
    Some((1, 1)),
)
.keywords(Keywords::BANDING)
.card();

pub static CARD: CardDef = Printed::ErrandOfDuty
    .abilities(&[Ability::spell().effect(&create_tokens(you(), &KNIGHT, 1))])
    .card()
    .creating(&[&KNIGHT]);
