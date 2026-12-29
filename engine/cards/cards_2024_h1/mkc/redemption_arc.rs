// Generated from the card store by `just card header`: notes go below the end marker.
//! Redemption Arc {2}{W}
//! Enchantment — Aura
//!
//! Enchant creature
//! Enchanted creature has indestructible and is goaded. (It attacks each combat if able and attacks
//! a player other than you if able.)
//! {1}{W}: Exile enchanted creature.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RedemptionArc
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::AddKeywords(Keywords::INDESTRUCTIBLE)],
        }),
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::GoadedMatching(Objects::AttachedTo),
            when: When::AsUsual,
        }),
        Ability::activated(Cost::mana(mana("{1}{W}"))).effect(&exile(Objects::AttachedTo)),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("Detaching Redemption Arc ends the goad on the creature")
                .interaction(&[Card::Naturalize])
                .hand(P0, &[Card::RedemptionArc])
                .hand(P1, &[Card::Naturalize])
                .battlefield(P0, &[Card::Plains, Card::Plains, Card::Plains])
                .battlefield(P1, &[Prop::Vanilla, Card::Forest, Card::Forest])
                .library(P0, &[Card::Plains, Card::Plains])
                .library(P1, &[Card::Forest, Card::Forest])
                .actions(&[
                    ME.casts(Card::RedemptionArc),
                    THEM.passes(),
                    advance_to(2, TurnStep::BeginningOfCombat),
                    THEM.casts(Card::Naturalize),
                    Resolve,
                    ME.has(Zone::Graveyard, Card::RedemptionArc, 1),
                    THEM.passes(),
                    THEM.done_attacking(),
                    THEM.attacking(Prop::Vanilla, 0),
                ]),
        ];
}
