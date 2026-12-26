// Generated from the card store by `just card header`: notes go below the end marker.
//! Culling Ritual {2}{B}{G}
//! Sorcery
//!
//! Destroy each nonland permanent with mana value 2 or less. Add {B} or {G} for each permanent
//! destroyed this way.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CullingRitual
    .abilities(&[Ability::spell().effect(&sequence(&[
        destroy(permanents(Filter::All(&[nonland(), mana_value_at_most(2)]))),
        Effect::AddManaInAnyCombination {
            player: you(),
            amount: Amount::ThatMany,
            colors: Colors::BLACK.union(Colors::GREEN),
        },
    ]))])
    .card();
