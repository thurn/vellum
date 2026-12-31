// Generated from the card store by `just card header`: notes go below the end marker.
//! Glittering Lion {2}{W}
//! Creature — Cat, 2/2
//!
//! Prevent all damage that would be dealt to this creature.
//! {3}: Until end of turn, this creature loses "Prevent all damage that would be dealt to this
//! creature." Any player may activate this ability.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::Replaced;

pub static CARD: CardDef = Printed::GlitteringLion
    .abilities(&[
        Ability::replacing(&Replacement {
            replaces: Replaced::Damage(&DamageMatch {
                source: Filter::Any,
                to: Some(Recipients::Permanents(Objects::This)),
                combat: None,
            }),
            rewrite: Rewrite::PreventAll,
        }),
        Ability::activated(Cost::mana(mana("{3}")))
            .any_player()
            .effect(&modify(
                this(),
                &[Modification::lose(0)],
                Duration::EndOfTurn,
            )),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
