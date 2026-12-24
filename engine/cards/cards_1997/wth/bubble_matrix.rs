// Generated from the card store by `just card header`: notes go below the end marker.
//! Bubble Matrix {4}
//! Artifact
//!
//! Prevent all damage that would be dealt to creatures.
// End of the generated card header.
// Provisional (unread b0201947c2df, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::Replaced;

pub static CARD: CardDef = Printed::BubbleMatrix
    .abilities(&[Ability::replacing(&Replacement {
        replaces: Replaced::Damage(&DamageMatch {
            source: Filter::Any,
            to: Some(Recipients::Permanents(permanents(Filter::Types(
                Types::CREATURE,
            )))),
            combat: None,
        }),
        rewrite: Rewrite::PreventAll,
    })])
    .card();
