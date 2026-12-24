//! Choices made as an effect resolves ([CR 608.2d](https://yawgatog.com/resources/magic-rules/#R6082d)):
//! "If an effect of a spell or ability offers any choices other than choices already made as
//! part of casting the spell, activating the ability, or otherwise putting the spell or
//! ability on the stack, the player announces these while applying the effect." The cases are
//! a keyword among those offered, a color for each mana among those offered, and an optional
//! sacrifice of several permanents or exile of several cards.

use vellum_engine::card::{Colors, ManaColor};
use vellum_engine::{DecisionKind, TurnStep, Zone, state::CounterKind};
use vellum_scenario::{P0, P1, Permanent, Pick, Scenario};
use vellum_scenario_types::{ME, Resolve, THEM, advance_to, stack};

use crate::{names, props};

const MOUSE: &str = names::MANIFOLD_MOUSE;
const MUERRA: &str = names::MUERRA_TRASH_TACTICIAN;
const TALENT: &str = names::SCAVENGERS_TALENT;
const BEARS: &str = props::GREEN_CREATURE.card;
const HOLE: &str = props::ARTIFACT.card;
const SCIMITAR: &str = props::EQUIPMENT.card;
const JACE: &str = props::PLANESWALKER.card;
const RACCOON: &str = names::RACCOON_RALLIER;
const SCULPTOR: &str = names::AEGIS_SCULPTOR;
const BOLT: &str = names::LIGHTNING_BOLT;

/// The keyword is chosen as the effect is applied, so an ability whose only target is gone
/// asks nothing (CR 608.2b), and the chosen keyword is the one given. Trample is bit 11 of
/// the keywords.
const KEYWORD: &[Scenario] = &[
    Scenario::new("Manifold Mouse gone before its trigger resolves is offered no keyword")
        .interaction(&[BOLT])
        .battlefield(P0, &[MOUSE])
        .battlefield(P1, &[names::MOUNTAIN])
        .hand(P1, &[BOLT])
        .actions(&[
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            THEM.casts(BOLT),
            THEM.targets(MOUSE),
            Resolve,
            ME.has(Zone::Graveyard, MOUSE, 1),
            // The trigger's only target is gone, so it leaves the stack with nothing asked.
            stack(0),
        ]),
    Scenario::new("Manifold Mouse chooses trample for itself and tramples over its blocker")
        .permanents(
            P0,
            &[Permanent::new(MOUSE).counters(CounterKind::PlusOne, 4)],
        )
        .permanents(P1, &[Permanent::new(BEARS)])
        .actions(&[
            advance_to(1, TurnStep::BeginningOfCombat),
            Resolve,
            ME.answers(DecisionKind::Mode, Pick::Number { n: 11 }),
            ME.attacks_with(MOUSE),
            THEM.chooses(DecisionKind::Blocker, BEARS),
            advance_to(1, TurnStep::EndOfCombat),
            THEM.life(17),
        ]),
];

/// Each mana's color is chosen among the colors the effect names, one mana at a time.
const COMBINATION: &[Scenario] = &[
    Scenario::new("Muerra alone adds one mana of the color chosen")
        .at(1, P0, TurnStep::Upkeep)
        // A creature spell its controller can cast holds the step open, so the mana is read
        // before it empties.
        .battlefield(P0, &[MUERRA, names::FOREST])
        .hand(P0, &[BEARS])
        .actions(&[
            advance_to(1, TurnStep::PrecombatMain),
            Resolve,
            ME.chooses_color(Colors::GREEN),
            ME.mana(ManaColor::Green, 1),
            ME.mana(ManaColor::Red, 0),
        ]),
    Scenario::new("Muerra and another Raccoon add one red and one green mana")
        .interaction(&[RACCOON])
        .at(1, P0, TurnStep::Upkeep)
        .battlefield(P0, &[MUERRA, RACCOON])
        .actions(&[
            advance_to(1, TurnStep::PrecombatMain),
            Resolve,
            ME.chooses_color(Colors::RED),
            ME.chooses_color(Colors::GREEN),
            ME.mana(ManaColor::Red, 1),
            ME.mana(ManaColor::Green, 1),
        ]),
];

/// A player sacrifices all the permanents an effect offers to have sacrificed or none, and one
/// with too few is not asked (CR 118.3).
const OPTIONAL_SACRIFICE: &[Scenario] = &[
    Scenario::new("Scavenger's Talent with two other nonland permanents asks nothing")
        .battlefield(
            P0,
            &[
                TALENT,
                HOLE,
                SCIMITAR,
                names::SWAMP,
                names::SWAMP,
                names::SWAMP,
                names::SWAMP,
                names::SWAMP,
            ],
        )
        .graveyard(P0, &[BEARS])
        .actions(&[
            ME.activates(TALENT, 1),
            Resolve,
            ME.activates(TALENT, 3),
            Resolve,
            advance_to(1, TurnStep::End),
            Resolve,
            stack(0),
            ME.has(Zone::Battlefield, HOLE, 1),
            ME.has(Zone::Battlefield, SCIMITAR, 1),
            ME.has(Zone::Graveyard, BEARS, 1),
        ]),
    Scenario::new("Scavenger's Talent sacrifices three others and returns a creature card")
        .interaction(&[MANALITH])
        .battlefield(
            P0,
            &[
                TALENT,
                HOLE,
                SCIMITAR,
                JACE,
                names::SWAMP,
                names::SWAMP,
                names::SWAMP,
                names::SWAMP,
                names::SWAMP,
            ],
        )
        .graveyard(P0, &[BEARS])
        .library(P1, &[names::PLAINS; 8])
        .actions(&[
            ME.activates(TALENT, 1),
            Resolve,
            ME.activates(TALENT, 3),
            Resolve,
            advance_to(1, TurnStep::End),
            Resolve,
            ME.picks_up_to(HOLE),
            ME.picks_up_to(SCIMITAR),
            // Level 2 triggers once for each permanent sacrificed.
            ME.chooses(DecisionKind::TriggerOrder, TALENT),
            ME.targets_player(THEM),
            ME.chooses(DecisionKind::TriggerOrder, TALENT),
            ME.targets_player(THEM),
            ME.targets_player(THEM),
            stack(3),
            Resolve,
            Resolve,
            Resolve,
            ME.has(Zone::Graveyard, HOLE, 1),
            ME.has(Zone::Graveyard, SCIMITAR, 1),
            ME.has(Zone::Graveyard, JACE, 1),
            ME.has(Zone::Battlefield, BEARS, 1),
            THEM.has(Zone::Graveyard, names::PLAINS, 6),
        ]),
    Scenario::new("a Talent sacrificed with other permanents triggers for each of them")
        .battlefield(
            P0,
            &[
                TALENT,
                HOLE,
                SCIMITAR,
                names::SWAMP,
                names::SWAMP,
                names::SWAMP,
                names::SWAMP,
                names::SWAMP,
                names::SWAMP,
                names::SWAMP,
                names::SWAMP,
            ],
        )
        .hand(P0, &[TALENT])
        .library(P1, &[names::PLAINS; 14])
        .actions(&[
            // The first Talent reaches level 3 before the second arrives at level 2.
            ME.activates(TALENT, 1),
            Resolve,
            ME.activates(TALENT, 3),
            Resolve,
            ME.casts(TALENT),
            Resolve,
            ME.activates(TALENT, 1),
            Resolve,
            advance_to(1, TurnStep::End),
            Resolve,
            ME.picks_up_to(TALENT),
            ME.picks_up_to(HOLE),
            // Both Talents' level 2 abilities trigger once for each of the three.
            ME.chooses(DecisionKind::TriggerOrder, TALENT),
            ME.targets_player(THEM),
            ME.chooses(DecisionKind::TriggerOrder, TALENT),
            ME.targets_player(THEM),
            ME.chooses(DecisionKind::TriggerOrder, TALENT),
            ME.targets_player(THEM),
            ME.chooses(DecisionKind::TriggerOrder, TALENT),
            ME.targets_player(THEM),
            ME.chooses(DecisionKind::TriggerOrder, TALENT),
            ME.targets_player(THEM),
            ME.targets_player(THEM),
            // Six triggers, each milling two.
            THEM.has(Zone::Graveyard, names::PLAINS, 12),
        ]),
];

const UPKEEP: Scenario = Scenario::setup()
    .at(1, P0, TurnStep::PostcombatMain)
    .battlefield(P0, &[SCULPTOR])
    .library(P0, &[names::PLAINS; 5])
    .library(P1, &[names::PLAINS; 5]);

/// "You may exile two cards from your graveyard. If you do, ..." is a cost with no mana, paid
/// whole or not at all ([CR 118.12]): "The action [do something] is a cost, paid when the spell
/// or ability resolves."
///
/// [CR 118.12]: https://yawgatog.com/resources/magic-rules/#R11812
const OPTIONAL_EXILE: &[Scenario] = &[
    UPKEEP
        .titled("exiling two cards from a graveyard as an ability resolves")
        .graveyard(P0, &[BEARS, HOLE, names::FOREST])
        .actions(&[
            advance_to(3, TurnStep::Upkeep),
            Resolve,
            ME.yes(),
            ME.picks(BEARS),
            ME.picks(names::FOREST),
            ME.has(Zone::Exile, BEARS, 1),
            ME.has(Zone::Exile, names::FOREST, 1),
            ME.has(Zone::Graveyard, HOLE, 1),
            ME.pt(SCULPTOR, 3, 4),
        ]),
    UPKEEP
        .titled("declining to exile two cards from a graveyard exiles none")
        .graveyard(P0, &[BEARS, BEARS])
        .actions(&[
            advance_to(3, TurnStep::Upkeep),
            Resolve,
            ME.no(),
            ME.has(Zone::Graveyard, BEARS, 2),
            ME.pt(SCULPTOR, 2, 3),
        ]),
    UPKEEP
        .titled("one card is too few to exile two, so nothing is offered")
        .graveyard(P0, &[BEARS])
        .actions(&[
            advance_to(3, TurnStep::Upkeep),
            Resolve,
            stack(0),
            ME.has(Zone::Graveyard, BEARS, 1),
            ME.pt(SCULPTOR, 2, 3),
        ]),
];

/// This module's scenarios by the card that has the effect, which the oracles play as
/// that card's ([`crate::library::by_card`]).
pub(crate) static BY_CARD: &[(&str, &[Scenario])] = &[
    (MOUSE, KEYWORD),
    (MUERRA, COMBINATION),
    (TALENT, OPTIONAL_SACRIFICE),
    (SCULPTOR, OPTIONAL_EXILE),
];
