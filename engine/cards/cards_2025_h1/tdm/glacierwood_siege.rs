// Generated from the card store by `just card header`: notes go below the end marker.
//! Glacierwood Siege {1}{G}{U}
//! Enchantment
//!
//! As this enchantment enters, choose Temur or Sultai.
//! • Temur — Whenever you cast an instant or sorcery spell, target player mills four cards.
//! • Sultai — You may play lands from your graveyard.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GlacierwoodSiege
    .anchors(&["Temur", "Sultai"])
    .abilities(&[
        Ability::replacing(&Replacement::choose_as_enters(ChosenKind::Anchor)),
        Ability::triggered(&Trigger::casts(Players::You, instant_or_sorcery()))
            .target(&TargetSpec::player())
            .effect(&mill(target_player(), 4))
            .anchored(0),
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::PlayLandsFrom(Zone::Graveyard),
            when: When::AsUsual,
        })
        .anchored(1),
    ])
    .card();
