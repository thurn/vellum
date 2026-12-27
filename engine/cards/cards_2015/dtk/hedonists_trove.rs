// Generated from the card store by `just card header`: notes go below the end marker.
//! Hedonist's Trove {5}{B}{B}
//! Enchantment
//!
//! When this enchantment enters, exile target opponent's graveyard.
//! You may play lands from among cards exiled with this enchantment.
//! You may cast spells from among cards exiled with this enchantment. You can't cast more than one
//! spell this way each turn.
// End of the generated card header.
// Provisional (oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::HedonistsTrove
    .abilities(&[
        Ability::triggered(&Trigger::ENTERS)
            .target(&TargetSpec::opponent())
            .effect(&exile_linked(graveyard_of(&target_player()))),
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::PlayLinkedOneSpellPerTurn,
            when: When::AsUsual,
        }),
    ])
    .card();
