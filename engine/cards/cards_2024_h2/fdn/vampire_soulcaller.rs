// Generated from the card store by `just card header`: notes go below the end marker.
//! Vampire Soulcaller {4}{B}
//! Creature — Vampire Warlock, 3/2
//!
//! Flying
//! This creature can't block.
//! When this creature enters, return target creature card from your graveyard to your hand.
// End of the generated card header.
// Phase draft f5d85cc23238: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::VampireSoulcaller
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::Block(Objects::This),
            when: When::Never,
        }),
        Ability::triggered(&Trigger::ENTERS)
            .target(&TargetSpec::one(
                TargetKind::GraveyardCard,
                Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
            ))
            .effect(&return_to_hand(target())),
    ])
    .card();
