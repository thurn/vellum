//! Life gained because of a spell ([CR 119.9]), and a life total exchanged with a creature's power
//! ([CR 701.12g]).
//!
//! [CR 119.9]: https://yawgatog.com/resources/magic-rules/#R1199
//! [CR 701.12g]: https://yawgatog.com/resources/magic-rules/#R70112g

use vellum_card::CounterKind;
use vellum_engine::{DecisionKind, TurnStep, Zone};
use vellum_scenario::{P0, P1, P2, Permanent, Pick, Scenario};
use vellum_scenario_types::{ME, Player, Resolve, THEM, stack, wins};

use super::multiplayer::{ADELINE, POD, REKI, URZA};
use crate::names;

const FIRESONG: &str = names::FIRESONG_AND_SUNSPEAKER;
const EVRA: &str = names::EVRA_HALCYON_WITNESS;
const HELIX: &str = names::LIGHTNING_HELIX;
const CLARION: &str = names::DEAFENING_CLARION;
const OFFERING: &str = names::DIVINE_OFFERING;
const STRIKE: &str = names::JUSTICE_STRIKE;
const AETHERBORN: &str = names::GIFTED_AETHERBORN;
const FAITH: &str = names::RENEWED_FAITH;
const WARDEN: &str = names::SOUL_WARDEN;
const BOLT: &str = names::LIGHTNING_BOLT;
const OUST: &str = names::OUST;
const SWORDS: &str = names::SWORDS_TO_PLOWSHARES;
const BEARS: &str = names::GRIZZLY_BEARS;
const GIANT: &str = names::HILL_GIANT;
const FEROCIDON: &str = names::RAMPAGING_FEROCIDON;
const PLAINS: &str = names::PLAINS;
const MOUNTAIN: &str = names::MOUNTAIN;
const FOREST: &str = names::FOREST;

/// "Whenever a white instant or sorcery spell causes you to gain life" ([CR 119.9]): "Such
/// abilities are treated as though they are written, 'Whenever a source causes [a player] to gain
/// life". The spell causes what its instructions do, whoever controls it: life they say to gain,
/// and the lifelink of the damage they have any source deal, one event for each source
/// ([CR 702.15e]). An ability causes the life that it says to gain itself.
///
/// [CR 119.9]: https://yawgatog.com/resources/magic-rules/#R1199
/// [CR 702.15e]: https://yawgatog.com/resources/magic-rules/#R70215e
const CAUSED_BY_A_SPELL: &[Scenario] = &[
    Scenario::new("A red and white spell that deals damage and gains life triggers twice")
        .interaction(&[HELIX, GIANT])
        .battlefield(P0, &[FIRESONG, PLAINS, MOUNTAIN])
        .hand(P0, &[HELIX])
        .battlefield(P1, &[GIANT])
        .actions(&[
            ME.casts(HELIX),
            ME.targets_player(THEM),
            Resolve,
            ME.life(26),
            THEM.life(17),
            ME.targets(GIANT),
            ME.targets_player(THEM),
            stack(2),
            Resolve,
            Resolve,
            THEM.life(14),
            THEM.has(Zone::Graveyard, GIANT, 1),
            // Its own damage is dealt by an ability, which has no lifelink.
            ME.life(26),
            stack(0),
        ]),
    Scenario::new("A red and white spell that damages several creatures at once triggers once")
        .interaction(&[CLARION, GIANT])
        .battlefield(P0, &[FIRESONG, PLAINS, MOUNTAIN, MOUNTAIN, MOUNTAIN])
        .hand(P0, &[CLARION])
        .battlefield(P1, &[GIANT, BEARS])
        .actions(&[
            ME.casts(CLARION),
            ME.answers(DecisionKind::Mode, Pick::Number { n: 0 }),
            ME.answers(DecisionKind::Mode, Pick::Pass),
            Resolve,
            ME.life(29),
            ME.targets_player(THEM),
            stack(1),
            Resolve,
            THEM.life(17),
        ]),
    Scenario::new("A white spell that gains 0 life triggers nothing")
        .interaction(&[OFFERING, names::MEMNITE])
        .battlefield(P0, &[FIRESONG, PLAINS, PLAINS])
        .hand(P0, &[OFFERING])
        .battlefield(P1, &[names::MEMNITE])
        .actions(&[
            ME.casts(OFFERING),
            Resolve,
            THEM.has(Zone::Graveyard, names::MEMNITE, 1),
            ME.life(20),
            stack(0),
        ]),
    Scenario::new("The lifelink of a creature that a white spell has deal damage triggers once")
        .interaction(&[STRIKE, AETHERBORN])
        .battlefield(P0, &[FIRESONG, AETHERBORN, PLAINS, MOUNTAIN])
        .hand(P0, &[STRIKE])
        .actions(&[
            ME.casts(STRIKE),
            ME.targets(AETHERBORN),
            Resolve,
            ME.life(22),
            ME.targets_player(THEM),
            stack(1),
            Resolve,
            THEM.life(17),
        ]),
    Scenario::new("The triggered ability of a cycled white instant triggers nothing")
        .interaction(&[FAITH])
        .battlefield(P0, &[FIRESONG, PLAINS, PLAINS])
        .hand(P0, &[FAITH])
        .actions(&[
            ME.activates(FAITH, 1),
            Resolve,
            ME.yes(),
            ME.life(22),
            Resolve,
            stack(0),
            THEM.life(20),
        ]),
    Scenario::new("The ability of a white permanent triggers nothing")
        .interaction(&[WARDEN])
        .battlefield(P0, &[FIRESONG, WARDEN, FOREST, FOREST])
        .hand(P0, &[BEARS])
        .actions(&[
            ME.casts(BEARS),
            Resolve,
            Resolve,
            ME.life(21),
            stack(0),
            THEM.life(20),
        ]),
    Scenario::new("A red spell that isn't white has lifelink and triggers nothing")
        .interaction(&[BOLT])
        .battlefield(P0, &[FIRESONG, MOUNTAIN])
        .hand(P0, &[BOLT])
        .actions(&[
            ME.casts(BOLT),
            ME.targets_player(THEM),
            Resolve,
            THEM.life(17),
            ME.life(23),
            stack(0),
        ]),
    Scenario::new("The ability can target a creature or a player and no planeswalker")
        .interaction(&[names::AJANI_CALLER_OF_THE_PRIDE])
        .at(2, P1, TurnStep::PrecombatMain)
        .battlefield(P0, &[FIRESONG, BEARS])
        .battlefield(P1, &[PLAINS, names::AJANI_CALLER_OF_THE_PRIDE])
        .hand(P1, &[OUST])
        .actions(&[
            THEM.casts(OUST),
            THEM.targets(BEARS),
            Resolve,
            ME.life(23),
            // Firesong and Sunspeaker and the two players.
            ME.deciding(DecisionKind::Target, 3),
            ME.targets_player(THEM),
            Resolve,
            THEM.life(17),
        ]),
];

/// With two opponents, a white spell of either causes its target's controller to gain life, and
/// only that player's ability triggers.
const CAUSED_BY_ANY_OPPONENT: &[Scenario] = &[POD
    .titled("A white spell of any opponent triggers only for the player it has gain life")
    .interaction(&[SWORDS, GIANT, ADELINE, URZA, REKI])
    .battlefield(P0, &[FIRESONG, GIANT])
    .battlefield(P1, &[FIRESONG])
    .battlefield(P2, &[PLAINS])
    .hand(P2, &[SWORDS])
    .at(3, P2, TurnStep::PrecombatMain)
    .actions(&[
        Player(P2).casts(SWORDS),
        Player(P2).targets(GIANT),
        Resolve,
        Player(P0).life(43),
        Player(P0).targets_player(Player(P1)),
        stack(1),
        Resolve,
        Player(P1).life(37),
        Player(P2).life(40),
    ])];

const FOUR: &[&str] = &[EVRA, PLAINS, PLAINS, PLAINS, PLAINS];

/// "Exchange your life total with Evra's power" ([CR 701.12g]): "each value becomes equal to the
/// previous value of the other." The power is set in layer 7b, so counters still apply after it
/// ([CR 613.4b]), and nothing happens when the player can't gain or lose the life or when Evra has
/// left ([CR 701.12a]).
///
/// [CR 613.4b]: https://yawgatog.com/resources/magic-rules/#R6134b
/// [CR 701.12a]: https://yawgatog.com/resources/magic-rules/#R70112a
/// [CR 701.12g]: https://yawgatog.com/resources/magic-rules/#R70112g
const LIFE_AND_POWER: &[Scenario] = &[
    Scenario::new("Exchanging a life total with a power twice brings both back")
        .battlefield(P0, FOUR)
        .permanents(P0, &[Permanent::new(PLAINS); 4])
        .actions(&[
            ME.activates(EVRA, 0),
            Resolve,
            ME.life(4),
            ME.pt(EVRA, 20, 4),
            ME.activates(EVRA, 0),
            Resolve,
            ME.life(20),
            ME.pt(EVRA, 4, 4),
        ]),
    Scenario::new("+1/+1 counters apply after the power that an exchange sets")
        .battlefield(P0, &[PLAINS; 4])
        .permanents(
            P0,
            &[Permanent::new(EVRA).counters(CounterKind::PlusOne, 2)],
        )
        .life(P0, 7)
        .actions(&[
            ME.activates(EVRA, 0),
            Resolve,
            ME.life(6),
            ME.pt(EVRA, 9, 6),
        ]),
    Scenario::new("A life total equal to the power stays, and the base power still changes")
        .battlefield(P0, &[PLAINS; 4])
        .permanents(
            P0,
            &[Permanent::new(EVRA).counters(CounterKind::PlusOne, 2)],
        )
        .life(P0, 6)
        .actions(&[
            ME.activates(EVRA, 0),
            Resolve,
            ME.life(6),
            ME.pt(EVRA, 8, 6),
        ]),
    Scenario::new("No exchange with a greater power happens while players can't gain life")
        .interaction(&[FEROCIDON])
        .battlefield(P0, FOUR)
        .battlefield(P1, &[FEROCIDON])
        .life(P0, 3)
        .actions(&[
            ME.activates(EVRA, 0),
            Resolve,
            ME.life(3),
            ME.pt(EVRA, 4, 4),
        ]),
    Scenario::new("An exchange with a smaller power happens while players can't gain life")
        .interaction(&[FEROCIDON])
        .battlefield(P0, FOUR)
        .battlefield(P1, &[FEROCIDON])
        .actions(&[
            ME.activates(EVRA, 0),
            Resolve,
            ME.life(4),
            ME.pt(EVRA, 20, 4),
        ]),
    Scenario::new("No exchange happens for a player whose life total can't change")
        .interaction(&[names::PLATINUM_EMPERION])
        .battlefield(P0, FOUR)
        .permanents(P0, &[Permanent::new(names::PLATINUM_EMPERION)])
        .actions(&[
            ME.activates(EVRA, 0),
            Resolve,
            ME.life(20),
            ME.pt(EVRA, 4, 4),
        ]),
    Scenario::new("A replaced life gain of an exchange leaves the power it sets alone")
        .interaction(&[names::ANGEL_OF_VITALITY])
        .battlefield(P0, FOUR)
        .permanents(P0, &[Permanent::new(names::ANGEL_OF_VITALITY)])
        .life(P0, 2)
        .actions(&[
            ME.activates(EVRA, 0),
            Resolve,
            ME.life(5),
            ME.pt(EVRA, 2, 4),
        ]),
    Scenario::new("No exchange happens once the creature has left the battlefield")
        .interaction(&[SWORDS])
        .battlefield(P0, FOUR)
        .battlefield(P1, &[PLAINS])
        .hand(P1, &[SWORDS])
        .actions(&[
            ME.activates(EVRA, 0),
            THEM.casts(SWORDS),
            Resolve,
            // Its ability has resolved too, since no player could respond to it.
            stack(0),
            ME.life(24),
            ME.has(Zone::Exile, EVRA, 1),
        ]),
    Scenario::new("Exchanging a life total with a negative power loses the game")
        .interaction(&[names::SHRINK])
        .battlefield(P0, FOUR)
        .permanents(P0, &[Permanent::new(FOREST)])
        .hand(P0, &[names::SHRINK])
        .actions(&[
            ME.casts(names::SHRINK),
            Resolve,
            ME.pt(EVRA, -1, 4),
            ME.activates(EVRA, 0),
            Resolve,
            wins(THEM),
        ]),
];

/// This module's scenarios by the card that has the effect, which the oracles play as
/// that card's ([`crate::library::by_card`]).
pub(crate) static BY_CARD: &[(&str, &[Scenario])] = &[
    (FIRESONG, CAUSED_BY_A_SPELL),
    (FIRESONG, CAUSED_BY_ANY_OPPONENT),
    (EVRA, LIFE_AND_POWER),
];
