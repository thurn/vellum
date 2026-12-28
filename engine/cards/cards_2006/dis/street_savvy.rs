// Generated from the card store by `just card header`: notes go below the end marker.
//! Street Savvy {G}
//! Enchantment — Aura
//!
//! Enchant creature
//! Enchanted creature gets +0/+2 and can block creatures with landwalk abilities as though they
//! didn't have those abilities.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "Enchanted creature ... can block creatures with landwalk abilities as though they didn't have
/// those abilities."
static BLOCKS_LANDWALKERS: RuleChange = RuleChange {
    players: Players::You,
    what: Governed::BlockDespiteLandwalk(Objects::AttachedTo),
    when: When::AsUsual,
};

pub static CARD: CardDef = Printed::StreetSavvy
    .abilities(&[
        Ability::spell().target(&TargetSpec::creature()),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::ModifyPt(0, 2)],
        }),
        Ability::rule_change(&BLOCKS_LANDWALKERS).in_paragraph_before(),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    /// Islandwalk.
    const SPY: &str = Card::MerfolkSpy;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("a creature with Street Savvy blocks an islandwalker")
                .interaction(&[SPY])
                .battlefield(P0, &[Prop::Vanilla, Card::Forest, Card::Island])
                .battlefield(P1, &[SPY])
                .hand(P0, &[Card::StreetSavvy])
                .library(P0, &[Card::Island; 3])
                .library(P1, &[Card::Island; 3])
                .actions(&[
                    ME.casts(Card::StreetSavvy),
                    ME.targets(Prop::Vanilla),
                    Resolve,
                    advance_to(1, TurnStep::BeginningOfCombat),
                    ME.passes(),
                    ME.done_attacking(),
                    advance_to(2, TurnStep::BeginningOfCombat),
                    THEM.passes(),
                    THEM.attacks_with(SPY),
                    ME.chooses(DecisionKind::Blocker, Prop::Vanilla),
                    advance_to(2, TurnStep::PostcombatMain),
                    THEM.has(Zone::Graveyard, SPY, 1),
                    ME.life(20),
                ]),
        ];
}
