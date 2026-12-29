// Generated from the card store by `just card header`: notes go below the end marker.
//! Massimo, the Magician {U}{R}{W}
//! Legendary Creature — Cat Wizard, 3/2
//!
//! Whenever Massimo or another creature you control enters, exile up to one target instant or
//! sorcery card with mana value 1 from your graveyard. If a card is exiled this way, that creature
//! gains "Whenever this creature deals combat damage to a player, copy the exiled card. You may
//! cast the copy without paying its mana cost."
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::Subject;

pub static CARD: CardDef = Printed::MassimoTheMagician
    .abilities(&[Ability::triggered(
        &const {
            Trigger::of(
                TriggerEvent::Enters,
                Subject::ThisOr(creature_you_control()),
            )
        },
    )
    .target(&TargetSpec::up_to_one(
        TargetKind::GraveyardCard,
        Filter::All(&[
            instant_or_sorcery(),
            Filter::Whose(&Players::You),
            mana_value_is(1),
        ]),
    ))
    .effect(&Effect::Keyword(&KeywordEffect::ExileAndGrantCombatCast {
        cards: target(),
        host: Objects::TriggeredOn,
    }))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const MASSIMO: &str = Card::MassimoTheMagician;
    const BEARS: &str = Card::GrizzlyBears;
    const BOLT: &str = Card::LightningBolt;
    const SHOCK: &str = Card::Shock;
    const MURDER: &str = Card::Murder;
    const PLAINS: &str = Card::Plains;
    const ISLAND: &str = Card::Island;
    const MOUNTAIN: &str = Card::Mountain;
    const FOREST: &str = Card::Forest;
    const SWAMP: &str = Card::Swamp;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("Two creatures each copy and cast only their own exiled card")
            .interaction(&[BOLT, SHOCK])
            .battlefield(P0, &[PLAINS, ISLAND, MOUNTAIN, FOREST, FOREST])
            .hand(P0, &[MASSIMO, BEARS])
            .graveyard(P0, &[BOLT, SHOCK])
            .library(P0, &[ISLAND, ISLAND, ISLAND, ISLAND])
            .library(P1, &[ISLAND, ISLAND, ISLAND, ISLAND])
            .actions(&[
                ME.casts(MASSIMO),
                Resolve,
                ME.target_count(1),
                ME.targets(BOLT),
                Resolve,
                ME.casts(BEARS),
                Resolve,
                ME.target_count(1),
                Resolve,
                ME.has(Zone::Exile, BOLT, 1),
                ME.has(Zone::Exile, SHOCK, 1),
                // Turn 3 DeclareAttackers: attack with Massimo only -> copies Lightning Bolt (3 dmg).
                advance_to(3, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.attacks_with(MASSIMO),
                ME.done_attacking(),
                ME.chooses(DecisionKind::CastOffer, BOLT),
                ME.targets_player(THEM),
                // 3 combat damage from Massimo + 3 from Lightning Bolt copy = 14 life.
                THEM.life(14),
                // Turn 5 DeclareAttackers: attack with Grizzly Bears only -> copies Shock (2 dmg).
                advance_to(5, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.attacks_with(BEARS),
                ME.done_attacking(),
                ME.chooses(DecisionKind::CastOffer, SHOCK),
                ME.targets_player(THEM),
                // 2 combat damage from Grizzly Bears + 2 from Shock copy = 10 life.
                THEM.life(10),
            ]),
        Scenario::new("Granted trigger still works after Massimo leaves the battlefield")
            .interaction(&[BOLT, MURDER])
            .battlefield(P0, &[MASSIMO, FOREST, FOREST])
            .battlefield(P1, &[SWAMP, SWAMP, SWAMP])
            .hand(P0, &[BEARS])
            .hand(P1, &[MURDER])
            .graveyard(P0, &[BOLT])
            .library(P0, &[ISLAND, ISLAND, ISLAND])
            .library(P1, &[ISLAND, ISLAND, ISLAND])
            .actions(&[
                ME.casts(BEARS),
                Resolve,
                ME.target_count(1),
                Resolve,
                ME.passes(),
                THEM.casts(MURDER),
                THEM.targets(MASSIMO),
                ME.has(Zone::Graveyard, MASSIMO, 1),
                advance_to(3, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.attacks_with(BEARS),
                ME.chooses(DecisionKind::CastOffer, BOLT),
                ME.targets_player(THEM),
                // 2 combat damage from Grizzly Bears + 3 from Lightning Bolt copy = 15 life.
                THEM.life(15),
            ]),
    ];
}
