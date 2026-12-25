// Generated from the card store by `just card header`: notes go below the end marker.
//! Colossus, Steel Stalwart {4}{G}
//! Legendary Creature — Mutant Hero, 4/5
//!
//! During your turn, Colossus has indestructible. (Damage and effects that say "destroy" don't
//! destroy him.)
//! Other Mutants you control get +1/+1.
// End of the generated card header.
// Provisional (unread bac233829c46, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ColossusSteelStalwart
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::This,
            condition: Some(Condition::TurnOf(Players::You)),
            modifications: &[Modification::AddKeywords(Keywords::INDESTRUCTIBLE)],
        }),
        Ability::static_ability(&LayerSpec {
            affected: Objects::Other(&permanents(Filter::All(&[
                Filter::Whose(&Players::You),
                Filter::Subtype(Subtype::Mutant),
            ]))),
            condition: None,
            modifications: &[Modification::ModifyPt(1, 1)],
        }),
    ])
    .card();
