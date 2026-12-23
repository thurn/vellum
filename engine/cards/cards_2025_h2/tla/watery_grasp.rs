// Generated from the card store by `just card header`: notes go below the end marker.
//! Watery Grasp {U}
//! Enchantment — Aura
//!
//! Enchant creature
//! Enchanted creature doesn't untap during its controller's untap step.
//! Waterbend {5}: Enchanted creature's owner shuffles it into their library. (While paying a
//! waterbend cost, you can tap your artifacts and creatures to help. Each one pays for {1}.)
// End of the generated card header.
// Provisional (proof, rulings, sampled): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::WateryGrasp
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::UntapInUntapStep(Objects::AttachedTo),
            when: When::Never,
        }),
        Ability::activated(Cost::of(ManaCost::generic(5), &[CostPart::waterbend(5)])).effect(
            &Effect::ShuffleInto {
                player: Players::OwnerOf(Objects::AttachedTo),
                cards: Objects::AttachedTo,
            },
        ),
    ])
    .card();
