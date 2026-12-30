// Generated from the card store by `just card header`: notes go below the end marker.
//! Flamekin Herald {2}{R}
//! Creature — Elemental Wizard, 3/2
//!
//! Commander spells you cast have cascade. (Whenever you cast a commander, exile cards from the top
//! of your library until you exile a nonland card with lesser mana value. You may cast it without
//! paying its mana cost. Put the exiled cards on the bottom in a random order.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "Commander spells you cast".
const YOUR_COMMANDER_SPELLS: Filter = Filter::All(&[
    Filter::Commander,
    yours(),
    Filter::InZone(Zone::Stack),
]);

pub static CARD: CardDef = Printed::FlamekinHerald
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: Objects::Everywhere(YOUR_COMMANDER_SPELLS),
        condition: None,
        modifications: &[Modification::grant_to_cards(0)],
    })])
    .grants(&[Ability::cascade()])
    .card();
