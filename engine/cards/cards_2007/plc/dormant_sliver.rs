// Generated from the card store by `just card header`: notes go below the end marker.
//! Dormant Sliver {2}{G}{U}
//! Creature — Sliver, 2/2
//!
//! All Sliver creatures have defender.
//! All Slivers have "When this permanent enters, draw a card."
// End of the generated card header.
// Provisional (unread 0e395311f547, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DormantSliver
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Subtype(Subtype::Sliver),
            ])),
            condition: None,
            modifications: &[Modification::AddKeywords(Keywords::DEFENDER)],
        }),
        Ability::static_ability(&LayerSpec {
            affected: permanents(Filter::Subtype(Subtype::Sliver)),
            condition: None,
            modifications: &[Modification::grant(0)],
        }),
    ])
    .grants(&[when_enters(&draw(you(), 1))])
    .card();
