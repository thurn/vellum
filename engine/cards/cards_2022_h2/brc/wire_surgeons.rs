// Generated from the card store by `just card header`: notes go below the end marker.
//! Wire Surgeons {4}{B}{B}
//! Creature — Human Artificer, 6/5
//!
//! Fear (This creature can't be blocked except by artifact creatures and/or black creatures.)
//! Each artifact creature card in your graveyard has encore. Its encore cost is equal to its mana
//! cost. (Exile it and pay its mana cost: For each opponent, create a token copy that attacks that
//! opponent this turn if able. They gain haste. Sacrifice them at the beginning of the next end
//! step. Activate only as a sorcery.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "Each artifact creature card in your graveyard".
const YOUR_ARTIFACT_CREATURE_CARDS: Filter = Filter::All(&[
    Filter::Types(Types::ARTIFACT),
    creature(),
    yours(),
    Filter::InZone(Zone::Graveyard),
]);

/// What encore does, whose delayed sacrifice is this card's ability at index 1.
static ENCORE: Effect = for_each_player(each_opponent(), &sequence(&Ability::encore_steps(1)));

pub static CARD: CardDef = Printed::WireSurgeons
    .keywords(Keywords::FEAR)
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::Everywhere(YOUR_ARTIFACT_CREATURE_CARDS),
            condition: None,
            modifications: &[Modification::grant_to_cards(0)],
        }),
        Ability::encore_sacrifice(),
    ])
    .grants(&[Ability::encore_for_its_mana_cost(&ENCORE)])
    .card();
