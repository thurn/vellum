// Generated from the card store by `just card header`: notes go below the end marker.
//! Dragon Hunter {W}
//! Creature — Human Warrior, 2/1
//!
//! Protection from Dragons
//! This creature can block Dragons as though it had reach.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DragonHunter
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: this(),
            condition: None,
            modifications: &[Modification::AddProtection(Protection::From(
                &Filter::Subtype(Subtype::Dragon),
            ))],
        }),
        Ability::rule_change(
            &const {
                RuleChange {
                    players: Players::You,
                    when: When::AsUsual,
                    what: Governed::ReachAgainst(Objects::This, &Filter::Subtype(Subtype::Dragon)),
                }
            },
        ),
    ])
    .card();
