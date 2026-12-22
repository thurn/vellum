// Generated from the card store by `just card header`: notes go below the end marker.
//! Nettle Sentinel {G}
//! Creature — Elf Warrior, 2/2
//!
//! This creature doesn't untap during your untap step.
//! Whenever you cast a green spell, you may untap this creature.
// End of the generated card header.
// Phase draft 75a30bcde2db: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::NettleSentinel
    .abilities(&[
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::UntapInUntapStep(Objects::This),
            when: When::Never,
        }),
        Ability::triggered(&Trigger::casts(Players::You, Filter::Colors(Colors::GREEN)))
            .effect(&may(you(), &Effect::Untap(this()))),
    ])
    .card();
