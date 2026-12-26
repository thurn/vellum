// Generated from the card store by `just card header`: notes go below the end marker.
//! Questing Beast {2}{G}{G}
//! Legendary Creature — Beast, 4/4
//!
//! Vigilance, deathtouch, haste
//! Questing Beast can't be blocked by creatures with power 2 or less.
//! Combat damage that would be dealt by creatures you control can't be prevented.
//! Whenever Questing Beast deals combat damage to an opponent, it deals that much damage to target
//! planeswalker that player controls.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::{Dealing, DealtTo, Subject};

pub static CARD: CardDef = Printed::QuestingBeast
    .keywords(
        Keywords::DEATHTOUCH
            .union(Keywords::HASTE)
            .union(Keywords::VIGILANCE),
    )
    .abilities(&[
        Ability::rule_change(&blocked_by(
            Objects::This,
            BlockedBy::Matching(&power_at_most(2)),
        )),
        Ability::rule_change(&RuleChange {
            players: Players::EachPlayer,
            what: Governed::PreventDamageBy {
                combat_only: true,
                source: creature_you_control(),
            },
            when: When::Never,
        }),
        Ability::triggered(
            &Trigger::deals_damage(Subject::This, Dealing::Combat, DealtTo::Player)
                .whose(Players::EachOpponent),
        )
        .target(
            &TargetSpec::one(TargetKind::Permanent, Filter::Types(Types::PLANESWALKER))
                .that_player_controls(),
        )
        .effect(&Effect::DealDamage {
            to: Recipients::Permanents(target()),
            amount: Amount::Carried,
        }),
    ])
    .wordings(&[Wording::of(2).refers(&[(1, Reference::It)])])
    .card();
