// Generated from the card store by `just card header`: notes go below the end marker.
//! Marang River Regent {4}{U}{U}
//! Creature — Dragon, 6/7
//!
//! Flying
//! When this creature enters, return up to two other target nonland permanents to their owners'
//! hands.
//!
//! Coil and Catch {3}{U}
//! Instant — Omen
//!
//! Draw three cards, then discard a card. (Then shuffle this card into its owner's library.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = card_with_shape(
    Card::MarangRiverRegent,
    PrintedShape::MarangRiverRegent,
    &[
        Printed::MarangRiverRegent
            .keywords(Keywords::FLYING)
            .abilities(&[when_enters(&return_to_hand(target()))
                .target(&TargetSpec::up_to(2, TargetKind::Permanent, nonland()).other())]),
        Printed::CoilAndCatch.abilities(&[
            Ability::spell().effect(&sequence(&[draw(you(), 3), discard(you(), 1)])),
        ]),
    ],
);
