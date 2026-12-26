//! Triggers caused by a creature dying and by a card moving into or out of a graveyard.
//! Leaves-the-battlefield abilities see the permanents before the move. A trigger that says
//! "from anywhere" sees the battlefield afterward (see CR 603.6c and CR 603.10a).

use vellum_card::{Castings, CounterKind, DecisionKind, FaceIx};
use vellum_engine::{TurnStep, Zone};
use vellum_scenario::{Action, P0, P1, P2, Scenario};
use vellum_scenario_types::{ME, Player, Resolve, THEM, stack};

use super::multiplayer::{ADELINE, POD, REKI, URZA};
use crate::names::{
    BODY_DROPPER, COUNTERSPELL, DOOMED_TRAVELER, DOUBLE_MAJOR, DREAD, EARTHBENDING_LESSON, FOREST,
    GEMRAZER, GRIZZLY_BEARS, HUSHBRINGER, ISLAND, LIGHTNING_BOLT, MOGG_FANATIC, MOUNTAIN, MURDER,
    PLAINS, PROFANE_MEMENTO, RAISE_THE_ALARM, SCRAPHEAP, SOUL_WARDEN, STREET_WRAITH, SWAMP,
    SYR_KONRAD_THE_GRIM, THALAKOS_SEER, TORMODS_CRYPT, UNMAKE, WALKING_BALLISTA, WASH_AWAY,
    WRATH_OF_GOD, ZODIAC_DRAGON,
};

const KONRAD: &str = SYR_KONRAD_THE_GRIM;
const CRYPT: &str = TORMODS_CRYPT;
const WRATH: &str = WRATH_OF_GOD;

const SILENT: &[Scenario] = &[
    Scenario::new("An artifact creature enters with counters but its death is silent")
        .interaction(&[WALKING_BALLISTA, SCRAPHEAP, LIGHTNING_BOLT])
        .battlefield(P0, &[SCRAPHEAP, PLAINS, PLAINS, MOUNTAIN])
        .battlefield(P1, &[HUSHBRINGER])
        .hand(P0, &[WALKING_BALLISTA, LIGHTNING_BOLT])
        .actions(&[
            ME.casts(WALKING_BALLISTA),
            ME.x(1),
            Resolve,
            ME.counters(WALKING_BALLISTA, CounterKind::PlusOne, 1),
            ME.casts(LIGHTNING_BOLT),
            ME.targets(WALKING_BALLISTA),
            Resolve,
            ME.has(Zone::Graveyard, WALKING_BALLISTA, 1),
            stack(0),
            ME.life(20),
        ]),
    Scenario::new("After the last silencing creature leaves the dying card can return")
        .interaction(&[ZODIAC_DRAGON, MURDER, LIGHTNING_BOLT])
        .battlefield(
            P0,
            &[HUSHBRINGER, ZODIAC_DRAGON, MOUNTAIN, SWAMP, SWAMP, SWAMP],
        )
        .hand(P0, &[LIGHTNING_BOLT, MURDER])
        .actions(&[
            ME.casts(LIGHTNING_BOLT),
            ME.targets(HUSHBRINGER),
            Resolve,
            ME.casts(MURDER),
            Resolve,
            stack(1),
            Resolve,
            ME.yes(),
            ME.has(Zone::Hand, ZODIAC_DRAGON, 1),
        ]),
    Scenario::new("A creature entering under an opponent's control causes no trigger")
        .interaction(&[SOUL_WARDEN, RAISE_THE_ALARM])
        .at(2, P1, TurnStep::PrecombatMain)
        .battlefield(P0, &[HUSHBRINGER])
        .battlefield(P1, &[SOUL_WARDEN, PLAINS, PLAINS])
        .hand(P1, &[RAISE_THE_ALARM])
        .actions(&[
            THEM.casts(RAISE_THE_ALARM),
            Resolve,
            stack(0),
            THEM.life(20),
        ]),
    Scenario::new("A creature's own trigger from the battlefield looks back at both deaths")
        .interaction(&[WRATH, ZODIAC_DRAGON])
        .battlefield(P0, &[HUSHBRINGER, PLAINS, PLAINS, PLAINS, PLAINS])
        .battlefield(P1, &[ZODIAC_DRAGON])
        .hand(P0, &[WRATH])
        .actions(&[
            ME.casts(WRATH),
            Resolve,
            stack(0),
            THEM.has(Zone::Graveyard, ZODIAC_DRAGON, 1),
        ]),
    Scenario::new("A card's own from-anywhere trigger works in the graveyard")
        .interaction(&[DREAD, MURDER])
        .battlefield(P0, &[HUSHBRINGER, SWAMP, SWAMP, SWAMP])
        .battlefield(P1, &[DREAD])
        .hand(P0, &[MURDER])
        .actions(&[
            ME.casts(MURDER),
            ME.targets(DREAD),
            Resolve,
            stack(1),
            Resolve,
            THEM.has(Zone::Graveyard, DREAD, 0),
            THEM.has(Zone::Library, DREAD, 1),
        ]),
    Scenario::new("An earthbent land stays in the graveyard when its death is silent")
        .interaction(&[EARTHBENDING_LESSON, MURDER])
        .battlefield(P0, &[FOREST, FOREST, FOREST, FOREST])
        .battlefield(P1, &[HUSHBRINGER, SWAMP, SWAMP, SWAMP])
        .hand(P0, &[EARTHBENDING_LESSON])
        .hand(P1, &[MURDER])
        .actions(&[
            ME.casts(EARTHBENDING_LESSON),
            Resolve,
            ME.passes(),
            THEM.casts(MURDER),
            THEM.targets(FOREST),
            stack(0),
            ME.has(Zone::Graveyard, FOREST, 1),
        ]),
    Scenario::new("Exiling an earthbent land still triggers its return")
        .interaction(&[EARTHBENDING_LESSON, UNMAKE])
        .battlefield(P0, &[FOREST, FOREST, FOREST, FOREST])
        .battlefield(P1, &[HUSHBRINGER, PLAINS, PLAINS, PLAINS])
        .hand(P0, &[EARTHBENDING_LESSON])
        .hand(P1, &[UNMAKE])
        .actions(&[
            ME.casts(EARTHBENDING_LESSON),
            Resolve,
            ME.passes(),
            THEM.casts(UNMAKE),
            THEM.targets(FOREST),
            Resolve,
            stack(0),
            ME.has(Zone::Exile, FOREST, 0),
            ME.controls(FOREST, 4),
        ]),
    Scenario::new("An opponent's Soul Warden misses the creature that silences entries")
        .interaction(&[SOUL_WARDEN])
        .battlefield(P0, &[PLAINS, PLAINS])
        .battlefield(P1, &[SOUL_WARDEN])
        .hand(P0, &[HUSHBRINGER])
        .actions(&[ME.casts(HUSHBRINGER), Resolve, stack(0), THEM.life(20)]),
    Scenario::new("Dying together suppresses both dies and leaves triggers")
        .interaction(&[WRATH, DOOMED_TRAVELER, THALAKOS_SEER])
        .at(2, P1, TurnStep::PrecombatMain)
        .battlefield(P0, &[HUSHBRINGER])
        .battlefield(
            P1,
            &[
                DOOMED_TRAVELER,
                THALAKOS_SEER,
                PLAINS,
                PLAINS,
                PLAINS,
                PLAINS,
            ],
        )
        .hand(P1, &[WRATH])
        .library(P1, &[FOREST])
        .actions(&[
            THEM.casts(WRATH),
            Resolve,
            ME.has(Zone::Graveyard, HUSHBRINGER, 1),
            THEM.has(Zone::Graveyard, DOOMED_TRAVELER, 1),
            THEM.has(Zone::Graveyard, THALAKOS_SEER, 1),
            stack(0),
        ]),
    Scenario::new("Sacrificing a creature still causes a trigger when its death cannot")
        .interaction(&[BODY_DROPPER, MOGG_FANATIC, KONRAD])
        .battlefield(P0, &[BODY_DROPPER, MOGG_FANATIC])
        .battlefield(P1, &[KONRAD, HUSHBRINGER])
        .actions(&[
            ME.activates(MOGG_FANATIC, 0),
            ME.targets_player(THEM),
            stack(2),
            Resolve,
            ME.counters(BODY_DROPPER, CounterKind::PlusOne, 1),
            Resolve,
            THEM.life(19),
            ME.life(20),
        ]),
    Scenario::new("A from-anywhere trigger checks whether the rule survived the death")
        .interaction(&[PROFANE_MEMENTO, LIGHTNING_BOLT])
        .battlefield(P0, &[PROFANE_MEMENTO, MOUNTAIN, MOUNTAIN])
        .battlefield(P1, &[HUSHBRINGER, GRIZZLY_BEARS])
        .hand(P0, &[LIGHTNING_BOLT, LIGHTNING_BOLT])
        .actions(&[
            ME.casts(LIGHTNING_BOLT),
            ME.targets(GRIZZLY_BEARS),
            Resolve,
            stack(0),
            ME.casts(LIGHTNING_BOLT),
            ME.targets(HUSHBRINGER),
            Resolve,
            stack(1),
            Resolve,
            ME.life(21),
        ]),
];

const GRAVEYARDS: &[Scenario] = &[
    POD.titled("One death causes the source to deal damage to both opponents")
        .interaction(&[ADELINE, URZA, REKI, LIGHTNING_BOLT])
        .battlefield(P0, &[KONRAD, MOUNTAIN])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .hand(P0, &[LIGHTNING_BOLT])
        .actions(&[
            ME.casts(LIGHTNING_BOLT),
            ME.targets(GRIZZLY_BEARS),
            Resolve,
            Resolve,
            ME.life(40),
            THEM.life(39),
            Player(P2).life(39),
        ]),
    Scenario::new("Cycling a creature from an opponent's hand deals damage before the draw")
        .interaction(&[STREET_WRAITH])
        .battlefield(P1, &[KONRAD])
        .hand(P0, &[STREET_WRAITH])
        .library(P0, &[FOREST])
        .actions(&[
            ME.activates(STREET_WRAITH, 0),
            stack(2),
            Resolve,
            ME.life(17),
            Resolve,
            ME.has(Zone::Hand, FOREST, 1),
        ]),
    Scenario::new("Countering a creature spell puts a creature card into its owner's graveyard")
        .battlefield(P0, &[FOREST, FOREST])
        .battlefield(P1, &[KONRAD, ISLAND, ISLAND])
        .hand(P0, &[GRIZZLY_BEARS])
        .hand(P1, &[COUNTERSPELL])
        .actions(&[
            ME.casts(GRIZZLY_BEARS),
            THEM.casts(COUNTERSPELL),
            Resolve,
            ME.has(Zone::Graveyard, GRIZZLY_BEARS, 1),
            stack(0),
            ME.life(19),
        ]),
    // Only the copy is a legal target because the original was cast from hand.
    Scenario::new("A countered copy of a creature spell is no creature card")
        .interaction(&[DOUBLE_MAJOR, WASH_AWAY])
        .battlefield(P0, &[FOREST, FOREST, ISLAND, ISLAND])
        .hand(P0, &[GRIZZLY_BEARS, DOUBLE_MAJOR])
        .battlefield(P1, &[KONRAD, ISLAND])
        .hand(P1, &[WASH_AWAY])
        .actions(&[
            ME.casts(GRIZZLY_BEARS),
            ME.casts(DOUBLE_MAJOR),
            Resolve,
            ME.passes(),
            THEM.casts(WASH_AWAY),
            Resolve,
            ME.controls(GRIZZLY_BEARS, 1),
            ME.has(Zone::Graveyard, GRIZZLY_BEARS, 0),
            ME.life(20),
        ]),
    Scenario::new("Both Soldier tokens die with the source and each causes one trigger")
        .interaction(&[WRATH, RAISE_THE_ALARM])
        .battlefield(
            P0,
            &[KONRAD, PLAINS, PLAINS, PLAINS, PLAINS, PLAINS, PLAINS],
        )
        .hand(P0, &[RAISE_THE_ALARM, WRATH])
        .actions(&[
            ME.casts(RAISE_THE_ALARM),
            Resolve,
            ME.casts(WRATH),
            Resolve,
            stack(2),
            Resolve,
            Resolve,
            THEM.life(18),
        ]),
    Scenario::new("Two cards of a merged creature leave the battlefield in one death")
        .interaction(&[GEMRAZER, MURDER])
        .battlefield(
            P0,
            &[GRIZZLY_BEARS, FOREST, FOREST, FOREST, SWAMP, SWAMP, SWAMP],
        )
        .battlefield(P1, &[KONRAD])
        .hand(P0, &[GEMRAZER, MURDER])
        .actions(&[
            Action::Cast {
                player: P0,
                card: GEMRAZER,
                face: FaceIx::FRONT,
                costs: Castings::only(0),
            },
            Resolve,
            ME.yes(),
            ME.casts(MURDER),
            ME.targets(GEMRAZER),
            Resolve,
            ME.picks(GRIZZLY_BEARS),
            ME.has(Zone::Graveyard, GRIZZLY_BEARS, 1),
            ME.has(Zone::Graveyard, GEMRAZER, 1),
            stack(1),
            Resolve,
            ME.life(19),
        ]),
    Scenario::new("Each creature card milled triggers once even with deaths silenced")
        .interaction(&[HUSHBRINGER])
        .battlefield(P0, &[KONRAD, SWAMP, SWAMP])
        .battlefield(P1, &[HUSHBRINGER])
        .library(P0, &[GRIZZLY_BEARS])
        .library(P1, &[GRIZZLY_BEARS])
        .actions(&[
            ME.activates(KONRAD, 1),
            Resolve,
            ME.has(Zone::Graveyard, GRIZZLY_BEARS, 1),
            THEM.has(Zone::Graveyard, GRIZZLY_BEARS, 1),
            ME.chooses(DecisionKind::TriggerOrder, KONRAD),
            stack(2),
            Resolve,
            Resolve,
            THEM.life(18),
            ME.life(20),
        ]),
    Scenario::new("A creature dying is not also a card arriving from another zone")
        .interaction(&[LIGHTNING_BOLT])
        .battlefield(P0, &[KONRAD, MOUNTAIN])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .hand(P0, &[LIGHTNING_BOLT])
        .actions(&[
            ME.casts(LIGHTNING_BOLT),
            ME.targets(GRIZZLY_BEARS),
            Resolve,
            stack(1),
            Resolve,
            THEM.life(19),
        ]),
    Scenario::new("The dying source sees each other creature die with it")
        .interaction(&[WRATH])
        .battlefield(P0, &[KONRAD, GRIZZLY_BEARS, PLAINS, PLAINS, PLAINS, PLAINS])
        .battlefield(P1, &[GRIZZLY_BEARS])
        .hand(P0, &[WRATH])
        .actions(&[
            ME.casts(WRATH),
            Resolve,
            ME.has(Zone::Graveyard, KONRAD, 1),
            ME.chooses(DecisionKind::TriggerOrder, KONRAD),
            stack(2),
            Resolve,
            Resolve,
            THEM.life(18),
        ]),
    Scenario::new("Only creature cards leaving your own graveyard deal damage")
        .interaction(&[CRYPT])
        .battlefield(P0, &[KONRAD, CRYPT, CRYPT])
        .graveyard(P0, &[GRIZZLY_BEARS, FOREST])
        .graveyard(P1, &[GRIZZLY_BEARS])
        .actions(&[
            ME.activates(CRYPT, 0),
            ME.targets_player(THEM),
            Resolve,
            stack(0),
            ME.activates(CRYPT, 0),
            ME.targets_player(ME),
            Resolve,
            stack(1),
            Resolve,
            THEM.life(19),
        ]),
];

pub(crate) static BY_CARD: &[(&str, &[Scenario])] = &[(HUSHBRINGER, SILENT), (KONRAD, GRAVEYARDS)];
