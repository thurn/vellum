// Generated from the card store by `just card header`: notes go below the end marker.
//! Solemn Doomguide {3}{B}{B}
//! Creature — Tiefling Cleric, 4/5
//!
//! Flying
//! Each creature card in your graveyard that's a Cleric, Rogue, Warrior, and/or Wizard has unearth
//! {1}{B}. ({1}{B}: Return the card to the battlefield. The creature gains haste. Exile it at the
//! beginning of the next end step or if it would leave the battlefield. Unearth only as a sorcery.)
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "Each creature card in your graveyard that's a Cleric, Rogue, Warrior, and/or Wizard".
const YOUR_PARTY_CARDS: Filter = Filter::All(&[
    Filter::Types(Types::CREATURE),
    Filter::PARTY_MEMBER,
    yours(),
    Filter::InZone(Zone::Graveyard),
]);

pub static CARD: CardDef = Printed::SolemnDoomguide
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::Everywhere(YOUR_PARTY_CARDS),
            condition: None,
            modifications: &[Modification::grant_to_cards(0)],
        }),
        Ability::unearth_exile(),
    ])
    .grants(&[Ability::unearth(mana("{1}{B}"), 1)])
    .card();
