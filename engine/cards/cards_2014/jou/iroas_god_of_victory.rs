// Generated from the card store by `just card header`: notes go below the end marker.
//! Iroas, God of Victory {2}{R}{W}
//! Legendary Enchantment Creature — God, 7/4
//!
//! Indestructible
//! As long as your devotion to red and white is less than seven, Iroas isn't a creature.
//! Creatures you control have menace.
//! Prevent all damage that would be dealt to attacking creatures you control.
// End of the generated card header.
// Provisional (unread b8de8b7016ba, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::Replaced;

pub static CARD: CardDef = Printed::IroasGodOfVictory
    .keywords(Keywords::INDESTRUCTIBLE)
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::This,
            condition: Some(Condition::Compare(
                Amount::Devotion {
                    players: Players::You,
                    colors: Colors::RED.union(Colors::WHITE),
                },
                Comparison::LessThan,
                Amount::Fixed(7),
            )),
            modifications: &[Modification::RemoveTypes(Types::CREATURE)],
        }),
        Ability::static_ability(&LayerSpec {
            affected: permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
            ])),
            condition: None,
            modifications: &[Modification::AddKeywords(Keywords::MENACE)],
        }),
        Ability::replacing(&Replacement {
            replaces: Replaced::Damage(&DamageMatch {
                source: Filter::Any,
                to: Some(Recipients::Permanents(permanents(Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Whose(&Players::You),
                    Filter::Attacking,
                ])))),
                combat: None,
            }),
            rewrite: Rewrite::PreventAll,
        }),
    ])
    .card();
