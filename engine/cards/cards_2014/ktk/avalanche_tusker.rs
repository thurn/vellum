// Generated from the card store by `just card header`: notes go below the end marker.
//! Avalanche Tusker {2}{G}{U}{R}
//! Creature — Elephant Warrior, 6/4
//!
//! Whenever this creature attacks, target creature defending player controls blocks it this combat
//! if able.
// End of the generated card header.
// Provisional (unread dc93c3b7165e, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AvalancheTusker
    .abilities(&[Ability::triggered(&Trigger::ATTACKS)
        .target(
            &TargetSpec::one(TargetKind::Permanent, Filter::Types(Types::CREATURE))
                .that_player_controls(),
        )
        .effect(&change_rule(
            &RuleChange {
                players: Players::You,
                what: Governed::BlocksIfAble {
                    blockers: target(),
                    attackers: this(),
                },
                when: When::AsUsual,
            },
            Duration::EndOfCombat,
        ))])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::It)])])
    .card();
