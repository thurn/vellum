// Generated from the card store by `just card header`: notes go below the end marker.
//! Grimoire Thief {U}{U}
//! Creature — Merfolk Rogue, 2/2
//!
//! Whenever this creature becomes tapped, exile the top three cards of target opponent's library
//! face down.
//! You may look at cards exiled with this creature.
//! {U}, Sacrifice this creature: Turn all cards exiled with this creature face up. Counter all
//! spells with those names.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GrimoireThief
    .abilities(&[
        Ability::triggered(&Trigger::BECOMES_TAPPED)
            .target(&TargetSpec::opponent())
            .effect(&Effect::Keyword(&KeywordEffect::FaceDown(
                FaceDownEffect::ExileFaceDownLinked(top_of_library(&target_player(), 3)),
            ))),
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::LookAtExiledWithThis,
            when: When::AsUsual,
        }),
        Ability::activated(Cost::of(mana("{U}"), &[CostPart::SACRIFICE])).effect(&sequence(&[
            turn_face_up(exiled_with_this()),
            counter(Objects::All {
                zone: Zone::Stack,
                filter: Filter::SameNameAs(&Objects::ExiledWithThis),
            }),
        ])),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const THIEF: &str = Card::GrimoireThief;
    const BEARS: &str = Prop::GreenCreature;

    pub const SCENARIOS: &[Scenario] = &[Scenario::new(
        "Grimoire Thief, sacrificed, counters your own spell that has an exiled card's name",
    )
    .battlefield(P0, &[THIEF, Card::Forest, Card::Forest, Card::Island])
    .hand(P0, &[BEARS])
    .library(P1, &[BEARS, Card::Island, Card::Island, Card::Island])
    .actions(&[
        ME.passes(),
        ME.passes(),
        ME.attacks_with(THIEF),
        Resolve,
        ME.passes(),
        ME.passes(),
        ME.passes(),
        ME.passes(),
        ME.casts(BEARS),
        ME.activates(THIEF, 2),
        Resolve,
        ME.has(Zone::Graveyard, THIEF, 1),
        ME.has(Zone::Graveyard, BEARS, 1),
        ME.controls(BEARS, 0),
    ])];
}
