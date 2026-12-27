// Generated from the card store by `just card header`: notes go below the end marker.
//! Sedris, the Traitor King {3}{U}{B}{R}
//! Legendary Creature — Zombie Warrior, 5/5
//!
//! Each creature card in your graveyard has unearth {2}{B}. ({2}{B}: Return the card to the
//! battlefield. The creature gains haste. Exile it at the beginning of the next end step or if it
//! would leave the battlefield. Unearth only as a sorcery.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "Each creature card in your graveyard".
const YOUR_CREATURE_CARDS: Filter = Filter::All(&[
    Filter::Types(Types::CREATURE),
    yours(),
    Filter::InZone(Zone::Graveyard),
]);

pub static CARD: CardDef = Printed::SedrisTheTraitorKing
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::Everywhere(YOUR_CREATURE_CARDS),
            condition: None,
            modifications: &[Modification::grant_to_cards(0)],
        }),
        Ability::unearth_exile(),
    ])
    .grants(&[Ability::unearth(mana("{2}{B}"), 1)])
    .card();
