//! Cards and creatures that an ability remembers: each card in exile with a memory counter, copied
//! at once ([`vellum_card::Effect::CreateCopies`]), "whenever you play a land or cast a spell this
//! way" of the cards an effect exiled ([`vellum_card::Trigger::PLAYS_THIS_WAY`]) and "if an Assassin
//! crewed it this turn" ([`vellum_card::Condition::CrewedThisTurnBy`]).

use vellum_card::Subtype;
use vellum_engine::{TurnStep, Zone};
use vellum_scenario::{P0, P1, Scenario};
use vellum_scenario_types::{Action, ME, Resolve, THEM, advance_to, stack};

use crate::{names, props};

const ALTAIR: &str = names::ALTAIR_IBN_LAAHAD;
const APPLE: &str = names::APPLE_OF_EDEN_ISU_RELIC;
const ADRESTIA: &str = names::ADRESTIA;
const FIRES: &str = names::FIRES_OF_MOUNT_DOOM;

/// "You may cast this card from exile.", a {3} 3/3.
const SCOURGE: &str = names::ETERNAL_SCOURGE;

/// A 1/1 Assassin.
const ASSASSIN: &str = names::ROYAL_ASSASSIN;
const BEARS: &str = props::GREEN_CREATURE.card;
const FOREST: &str = names::FOREST;
const ISLAND: &str = names::ISLAND;
const MOUNTAIN: &str = names::MOUNTAIN;
const PLAINS: &str = names::PLAINS;
/// "Sacrifice this enchantment: Return target creature to its owner's hand."
const SEAL: &str = names::SEAL_OF_REMOVAL;
const CREW: u8 = 1;

const TO_COMBAT: Action = advance_to(1, TurnStep::BeginningOfCombat);

/// "Then for each creature card you own in exile with a memory counter on it, create a tapped and
/// attacking token that's a copy of it. Exile those tokens at end of combat."
const COPIED: &[Scenario] = &[
    Scenario::new("Altaïr copies the Assassin card he exiles and exiles the token after combat")
        .interaction(&[ASSASSIN])
        .battlefield(P0, &[ALTAIR])
        .graveyard(P0, &[ASSASSIN])
        // No memory counter is on this one.
        .exile(P0, &[BEARS])
        .actions(&[
            TO_COMBAT,
            ME.passes(),
            ME.attacks_with(ALTAIR),
            ME.target_count(1),
            Resolve,
            ME.has(Zone::Exile, ASSASSIN, 1),
            ME.controls(ASSASSIN, 1),
            ME.tapped(ASSASSIN, 1),
            ME.controls(BEARS, 0),
            advance_to(1, TurnStep::PostcombatMain),
            // 3 damage from Altaïr and 1 from the token.
            THEM.life(16),
            ME.controls(ASSASSIN, 0),
            ME.has(Zone::Exile, ASSASSIN, 1),
        ]),
    Scenario::new("Altaïr copies a card he exiled on an earlier turn again")
        .interaction(&[ASSASSIN])
        .battlefield(P0, &[ALTAIR])
        .graveyard(P0, &[ASSASSIN])
        .library(P0, &[PLAINS, PLAINS])
        .library(P1, &[PLAINS, PLAINS])
        .actions(&[
            TO_COMBAT,
            ME.passes(),
            ME.attacks_with(ALTAIR),
            ME.target_count(1),
            Resolve,
            advance_to(1, TurnStep::PostcombatMain),
            THEM.life(16),
            advance_to(3, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(ALTAIR),
            // With no Assassin card in the graveyard the ability has no target.
            Resolve,
            ME.controls(ASSASSIN, 1),
            advance_to(3, TurnStep::PostcombatMain),
            THEM.life(12),
            ME.controls(ASSASSIN, 0),
        ]),
];

/// "Until end of turn, whenever you play a land or cast a spell this way, its owner draws a card."
const PLAYED_THIS_WAY: &[Scenario] = &[
    Scenario::new("The owner draws for a land and a spell played with Apple of Eden")
        .battlefield(P0, &[APPLE, PLAINS, PLAINS])
        .hand(P1, &[FOREST, BEARS, ISLAND])
        .library(P1, &[PLAINS, PLAINS, PLAINS])
        .actions(&[
            ME.activates(APPLE, 0),
            ME.life(16),
            Resolve,
            THEM.has_cards(Zone::Hand, 0),
            ME.plays(FOREST),
            stack(1),
            Resolve,
            THEM.has_cards(Zone::Hand, 1),
            // Mana of any type can be spent to cast it.
            ME.casts(BEARS),
            stack(2),
            Resolve,
            THEM.has_cards(Zone::Hand, 2),
            Resolve,
            ME.controls(BEARS, 1),
            ME.controls(FOREST, 1),
            // Only the card that is still in exile returns.
            advance_to(2, TurnStep::Upkeep),
            THEM.has(Zone::Hand, ISLAND, 1),
            THEM.has(Zone::Hand, PLAINS, 2),
            ME.controls(BEARS, 1),
        ]),
    Scenario::new("A land from its controller's hand is not played with Apple of Eden")
        .battlefield(P0, &[APPLE, PLAINS])
        .hand(P0, &[PLAINS])
        // Two lands could cast the creature, so the turn waits for its player.
        .hand(P1, &[BEARS])
        .actions(&[
            ME.activates(APPLE, 0),
            Resolve,
            ME.plays(PLAINS),
            stack(0),
            THEM.has_cards(Zone::Hand, 0),
        ]),
];

/// "Exile the top card of your library. You may play that card this turn. When you play a card this
/// way, Fires of Mount Doom deals 2 damage to each player."
const PLAYED_ONCE: &[Scenario] = &[
    Scenario::new("Fires of Mount Doom deals damage as the exiled land is played")
        .battlefield(P0, &[FIRES, MOUNTAIN, MOUNTAIN, MOUNTAIN])
        .library(P0, &[FOREST, PLAINS])
        .actions(&[
            ME.activates(FIRES, 1),
            Resolve,
            ME.has(Zone::Exile, FOREST, 1),
            ME.plays(FOREST),
            stack(1),
            Resolve,
            ME.life(18),
            THEM.life(18),
        ]),
    Scenario::new("Fires of Mount Doom deals damage before the exiled spell resolves")
        .battlefield(P0, &[FIRES, MOUNTAIN, MOUNTAIN, MOUNTAIN, FOREST, FOREST])
        .library(P0, &[BEARS, PLAINS])
        .actions(&[
            ME.activates(FIRES, 1),
            Resolve,
            ME.casts(BEARS),
            stack(2),
            Resolve,
            ME.life(18),
            THEM.life(18),
            Resolve,
            ME.controls(BEARS, 1),
        ]),
    Scenario::new("Fires of Mount Doom ignores a land played from its controller's hand")
        .battlefield(P0, &[FIRES, MOUNTAIN, MOUNTAIN, MOUNTAIN])
        .hand(P0, &[PLAINS])
        .library(P0, &[FOREST, ISLAND])
        .actions(&[
            ME.activates(FIRES, 1),
            Resolve,
            ME.plays(PLAINS),
            stack(0),
            advance_to(1, TurnStep::PostcombatMain),
            ME.life(20),
            THEM.life(20),
        ]),
    // "If you don't play the exiled card this turn using that casting permission", it deals none.
    Scenario::new("Fires of Mount Doom ignores the exiled card cast by its own permission")
        .interaction(&[SCOURGE])
        .battlefield(
            P0,
            &[
                FIRES, MOUNTAIN, MOUNTAIN, MOUNTAIN, MOUNTAIN, MOUNTAIN, MOUNTAIN,
            ],
        )
        .library(P0, &[SCOURGE, PLAINS])
        .actions(&[
            ME.activates(FIRES, 1),
            Resolve,
            ME.has(Zone::Exile, SCOURGE, 1),
            ME.casts(SCOURGE),
            stack(1),
            Resolve,
            ME.controls(SCOURGE, 1),
            ME.life(20),
            THEM.life(20),
        ]),
];

/// "Whenever Adrestia attacks, if an Assassin crewed it this turn, draw a card."
const CREWED_BY: &[Scenario] = &[
    Scenario::new("An Assassin that crewed Adrestia counts once it has left")
        .interaction(&[ASSASSIN, SEAL])
        .battlefield(P0, &[ADRESTIA, ASSASSIN, SEAL])
        .library(P0, &[PLAINS])
        .actions(&[
            ME.activates(ADRESTIA, CREW),
            Resolve,
            ME.activates(SEAL, 0),
            ME.targets(ASSASSIN),
            Resolve,
            ME.controls(ASSASSIN, 0),
            TO_COMBAT,
            ME.passes(),
            ME.attacks_with(ADRESTIA),
            Resolve,
            ME.has(Zone::Hand, PLAINS, 1),
            ME.has_subtype(ADRESTIA, Subtype::Assassin, true),
        ]),
    Scenario::new("Adrestia's ability does not trigger when no Assassin crewed it")
        .battlefield(P0, &[ADRESTIA, BEARS])
        .library(P0, &[PLAINS])
        .actions(&[
            ME.activates(ADRESTIA, CREW),
            Resolve,
            TO_COMBAT,
            ME.passes(),
            ME.attacks_with(ADRESTIA),
            advance_to(1, TurnStep::DeclareAttackers),
            stack(0),
            ME.has(Zone::Hand, PLAINS, 0),
        ]),
    // CR 608.2h: the condition is asked of Adrestia as it last existed on the battlefield.
    Scenario::new("Adrestia returned to hand still draws for the Assassin that crewed it")
        .interaction(&[ASSASSIN, SEAL])
        .battlefield(P0, &[ADRESTIA, ASSASSIN, SEAL])
        .library(P0, &[PLAINS])
        .actions(&[
            ME.activates(ADRESTIA, CREW),
            Resolve,
            TO_COMBAT,
            ME.passes(),
            ME.attacks_with(ADRESTIA),
            stack(1),
            ME.activates(SEAL, 0),
            ME.targets(ADRESTIA),
            Resolve,
            ME.has(Zone::Hand, ADRESTIA, 1),
            Resolve,
            ME.has(Zone::Hand, PLAINS, 1),
        ]),
];

/// This module's scenarios by the card that has the effect, which the oracles play as
/// that card's ([`crate::library::by_card`]).
pub(crate) static BY_CARD: &[(&str, &[Scenario])] = &[
    (ALTAIR, COPIED),
    (APPLE, PLAYED_THIS_WAY),
    (FIRES, PLAYED_ONCE),
    (ADRESTIA, CREWED_BY),
];
