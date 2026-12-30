// Generated from the card store by `just card header`: notes go below the end marker.
//! Ghostly Flame {B}{R}
//! Enchantment
//!
//! Black and/or red permanents and spells are colorless sources of damage.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GhostlyFlame
    .abilities(&[Ability::rule_change(&RuleChange {
        players: Players::EachPlayer,
        what: Governed::DamageSourceIsColorless(Filter::Colors(Colors::BLACK.union(Colors::RED))),
        when: When::AsUsual,
    })])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const FLAME: &str = Card::GhostlyFlame;
    const BLACKSMITH: &str = Card::RepentantBlacksmith;
    const COP: &str = Card::CircleOfProtectionRed;
    const GIANT: &str = Card::HillGiant;

    pub const SCENARIOS: &[Scenario] = &[
        // Repentant Blacksmith is a 1/2 with protection from red.
        Scenario::new("protection from red doesn't prevent the damage of a red creature")
            .interaction(&[BLACKSMITH, GIANT])
            .battlefield(P0, &[FLAME, GIANT])
            .battlefield(P1, &[BLACKSMITH])
            .actions(&[
                ME.attacks_with(GIANT),
                THEM.chooses(DecisionKind::Blocker, BLACKSMITH),
                advance_to(1, TurnStep::PostcombatMain),
                THEM.has(Zone::Graveyard, BLACKSMITH, 1),
            ]),
        // Ruling: "It does not change the color of the source". Hill Giant is still red, so it can't
        // block the attacker.
        Scenario::new("a red creature still can't block one with protection from red")
            .interaction(&[BLACKSMITH, GIANT])
            .battlefield(P0, &[FLAME, BLACKSMITH])
            .battlefield(P1, &[GIANT])
            .actions(&[
                ME.attacks_with(BLACKSMITH),
                advance_to(1, TurnStep::PostcombatMain),
                THEM.life(19),
            ]),
        // Ruling: "A red spell can't target a creature with Protection from Red due to this."
        Scenario::new("a red spell still can't target a creature with protection from red")
            .interaction(&[BLACKSMITH, Card::LightningBolt])
            .battlefield(P0, &[FLAME, Card::Mountain])
            .battlefield(P1, &[BLACKSMITH])
            .hand(P0, &[Card::LightningBolt])
            .actions(&[
                ME.casts(Card::LightningBolt),
                ME.deciding(DecisionKind::Target, 2),
                ME.targets_player(THEM),
                Resolve,
                THEM.life(17),
            ]),
        // Ruling: "the damage is colorless and all the other colors are forgotten." Putrid Leech is
        // black and green, and a green source of damage only without Ghostly Flame.
        Scenario::new("a black and green creature is no green source of damage")
            .interaction(&[Card::StoryCircle, Card::PutridLeech])
            .battlefield(P0, &[Card::Plains; 4])
            .hand(P0, &[Card::StoryCircle])
            .battlefield(P1, &[FLAME, Card::PutridLeech])
            .library(P1, &[Card::Island; 3])
            .actions(&[
                ME.casts(Card::StoryCircle),
                Resolve,
                ME.chooses_color(Colors::GREEN),
                advance_to(2, TurnStep::BeginningOfCombat),
                THEM.passes(),
                ME.activates(Card::StoryCircle, 1),
                THEM.passes(),
                THEM.passes(),
                THEM.attacks_with(Card::PutridLeech),
                advance_to(2, TurnStep::PostcombatMain),
                ME.life(18),
            ]),
        // The one red permanent is no red source of damage, so there is none to choose.
        Scenario::new("a red creature can't be chosen as a red source")
            .interaction(&[COP, GIANT])
            .at(2, P1, TurnStep::PrecombatMain)
            .battlefield(P0, &[FLAME, COP, Card::Plains])
            .battlefield(P1, &[GIANT])
            .actions(&[
                advance_to(2, TurnStep::BeginningOfCombat),
                THEM.passes(),
                ME.activates(COP, 0),
                THEM.attacks_with(GIANT),
                advance_to(2, TurnStep::PostcombatMain),
                ME.life(17),
            ]),
        // The shield rechecks the source as it would deal the damage (see CR 609.7b), and by then
        // Ghostly Flame is there.
        Scenario::new("a shield against a red source doesn't stop one that became colorless")
            .interaction(&[COP, GIANT])
            .at(2, P1, TurnStep::PrecombatMain)
            .battlefield(P0, &[COP, Card::Plains])
            .battlefield(P1, &[Card::Swamp, Card::Mountain, GIANT])
            .hand(P1, &[FLAME])
            .actions(&[
                THEM.casts(FLAME),
                ME.activates(COP, 0),
                ME.picks(GIANT),
                Resolve,
                advance_to(2, TurnStep::BeginningOfCombat),
                THEM.passes(),
                THEM.attacks_with(GIANT),
                advance_to(2, TurnStep::PostcombatMain),
                ME.life(17),
            ]),
    ];
}
