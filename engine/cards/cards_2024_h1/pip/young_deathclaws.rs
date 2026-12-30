// Generated from the card store by `just card header`: notes go below the end marker.
//! Young Deathclaws {2}{B}{G}
//! Creature — Lizard Mutant, 4/2
//!
//! Menace (This creature can't be blocked except by two or more creatures.)
//! Each creature card in your graveyard has scavenge. The scavenge cost is equal to its mana cost.
//! (Exile a creature card from your graveyard and pay its mana cost: Put a number of +1/+1 counters
//! equal to that card's power on target creature. Scavenge only as a sorcery.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const YOUR_CREATURE_CARDS: Filter =
    Filter::All(&[creature(), yours(), Filter::InZone(Zone::Graveyard)]);

pub static CARD: CardDef = Printed::YoungDeathclaws
    .keywords(Keywords::MENACE)
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: Objects::Everywhere(YOUR_CREATURE_CARDS),
        condition: None,
        modifications: &[Modification::grant_to_cards(0)],
    })])
    .grants(&[Ability::scavenge_for_its_mana_cost()])
    .card();
