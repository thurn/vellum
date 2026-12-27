// Generated from the card store by `just card header`: notes go below the end marker.
//! Exquisite Firecraft {1}{R}{R}
//! Sorcery
//!
//! Exquisite Firecraft deals 4 damage to any target.
//! Spell mastery — If there are two or more instant and/or sorcery cards in your graveyard, this
//! spell can't be countered.
// End of the generated card header.
// Provisional (oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ExquisiteFirecraft
    .abilities(&[
        Ability::spell()
            .target(&TargetSpec::any_target())
            .effect(&deal_damage_to_any_target(4)),
        Ability::rule_change(&RuleChange {
            players: Players::EachPlayer,
            what: Governed::Counter(Objects::This),
            when: When::Never,
        })
        .only_if(&spell_mastery()),
    ])
    .flavor_words(&[FlavorWord::new(1, "Spell mastery")])
    .card();
