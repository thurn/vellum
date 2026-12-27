// Generated from the card store by `just card header`: notes go below the end marker.
//! Witchbane Orb {4}
//! Artifact
//!
//! When this artifact enters, destroy all Curses attached to you.
//! You have hexproof. (You can't be the target of spells or abilities your opponents control,
//! including Aura spells.)
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::WitchbaneOrb
    .abilities(&[
        when_enters(&destroy(permanents(Filter::All(&[
            Filter::Subtype(Subtype::Curse),
            Filter::AttachedToPlayer(&Players::You),
        ])))),
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::Player(PlayerRules::HEXPROOF),
            when: When::AsUsual,
        }),
    ])
    .card();
