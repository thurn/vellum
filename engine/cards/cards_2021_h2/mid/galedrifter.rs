// Generated from the card store by `just card header`: notes go below the end marker.
//! Galedrifter {3}{U}
//! Creature — Hippogriff, 3/2
//!
//! Flying
//! Disturb {4}{U} (You may cast this card from your graveyard transformed for its disturb cost.)
//!
//! Waildrifter
//! Creature — Hippogriff Spirit, 2/2
//!
//! Flying
//! If Waildrifter would be put into a graveyard from anywhere, exile it instead.
// End of the generated card header.
// Provisional (oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = card_with_shape(
    Card::Galedrifter,
    PrintedShape::Galedrifter,
    &[
        Printed::Galedrifter
            .keywords(Keywords::FLYING)
            .casting(&[CastingOption::Disturb(mana("{4}{U}"))]),
        Printed::Waildrifter
            .keywords(Keywords::FLYING)
            .abilities(&[Ability::replacing(&Replacement::put_into(
                &Filter::Named("Waildrifter"),
                Zone::Graveyard,
                Zone::Exile,
            ))])
            .casting(&[CastingOption::Disturb(mana("{4}{U}"))]),
    ],
);
