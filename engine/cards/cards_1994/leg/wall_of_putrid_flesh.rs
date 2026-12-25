// Generated from the card store by `just card header`: notes go below the end marker.
//! Wall of Putrid Flesh {2}{B}
//! Creature — Wall, 2/4
//!
//! Defender (This creature can't attack.)
//! Protection from white
//! Prevent all damage that would be dealt to this creature by enchanted creatures.
// End of the generated card header.
// Provisional (unread 07cb9e2f93bc, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::Replaced;

pub static CARD: CardDef = Printed::WallOfPutridFlesh
    .keywords(Keywords::DEFENDER)
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: this(),
            condition: None,
            modifications: &[Modification::AddProtection(Protection::Colors(
                Colors::WHITE,
            ))],
        }),
        Ability::replacing(&Replacement {
            replaces: Replaced::Damage(&DamageMatch {
                source: Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Enchanted { ours: false },
                ]),
                to: Some(Recipients::Permanents(Objects::This)),
                combat: None,
            }),
            rewrite: Rewrite::PreventAll,
        }),
    ])
    .card();
