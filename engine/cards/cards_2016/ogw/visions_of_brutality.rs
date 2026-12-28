// Generated from the card store by `just card header`: notes go below the end marker.
//! Visions of Brutality {1}{B}
//! Enchantment — Aura
//!
//! Devoid (This card has no color.)
//! Enchant creature
//! Enchanted creature can't block.
//! Whenever enchanted creature deals damage, its controller loses that much life.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::{Dealing, DealtTo, Subject};

pub static CARD: CardDef = Printed::VisionsOfBrutality
    .keywords(Keywords::DEVOID)
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::Block(Objects::AttachedTo),
            when: When::Never,
        }),
        Ability::triggered(&Trigger::deals_damage(
            Subject::AttachedTo,
            Dealing::Any,
            DealtTo::Anything,
        ))
        .effect(&Effect::LoseLife {
            player: controller_of(that_card()),
            amount: Amount::Carried,
        }),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[
        // The creature's controller, not the Aura's.
        Scenario::new(
            "an opponent's enchanted creature costs that opponent life as it deals damage",
        )
        .hand(P0, &[Card::VisionsOfBrutality])
        .battlefield(P0, &[Card::Swamp, Card::Swamp])
        .battlefield(P1, &[Prop::Vanilla])
        .actions(&[
            ME.casts(Card::VisionsOfBrutality),
            Resolve,
            advance_to(2, TurnStep::BeginningOfCombat),
            THEM.passes(),
            THEM.attacks_with(Prop::Vanilla),
            advance_to(2, TurnStep::PostcombatMain),
            THEM.life(18),
            ME.life(18),
        ]),
    ];
}
