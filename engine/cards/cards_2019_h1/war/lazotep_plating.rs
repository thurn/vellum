// Generated from the card store by `just card header`: notes go below the end marker.
//! Lazotep Plating {1}{U}
//! Instant
//!
//! Amass Zombies 1. (Put a +1/+1 counter on an Army you control. It's also a Zombie. If you don't
//! control an Army, create a 0/0 black Zombie Army creature token first.)
//! You and permanents you control gain hexproof until end of turn. (You and they can't be the
//! targets of spells or abilities your opponents control.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::LazotepPlating
    .abilities(&[Ability::spell().effect(&sequence(&[
        amass(crate::tokens::ZOMBIES, 1),
        change_rule(
            &RuleChange {
                players: you(),
                what: Governed::Player(PlayerRules::HEXPROOF),
                when: When::AsUsual,
            },
            Duration::EndOfTurn,
        ),
        modify(
            permanents(Filter::Whose(&you())),
            &[Modification::AddKeywords(Keywords::HEXPROOF)],
            Duration::EndOfTurn,
        ),
    ]))])
    .card()
    .creating(&[&crate::tokens::ZOMBIE_ARMY]);
