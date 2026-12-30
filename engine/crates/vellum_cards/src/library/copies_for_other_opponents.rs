//! Spells that are copied, put away or paid for as a later spell is cast: a delayed trigger that
//! keeps the X of the spell that made it, `StackEffect::CopyForOtherOpponents`, a target of the
//! other of two card types, a countered ability whose source is destroyed, a cast spell put into a
//! library, and a cost lowered by the cards a scry looked at.
//!
//! "If the player chooses to change some or all of the targets, the new targets must be legal"
//! ([CR 707.10c]).
//!
//! [CR 707.10c]: https://yawgatog.com/resources/magic-rules/#R70710c

use vellum_engine::{DecisionKind, Seat, TurnStep, Zone};
use vellum_scenario::{P0, P1, P2, Permanent, Pick, Scenario};
use vellum_scenario_types::{ME, Player, Resolve, THEM, stack};

use crate::names;

const THUNDER: &str = names::STORM_KINGS_THUNDER;
const ZEVLOR: &str = names::ZEVLOR_ELTUREL_EXILE;
const SLIME: &str = names::GREEN_SLIME;
const GALE: &str = names::GALE_WATERDEEP_PRODIGY;
const NEERA: &str = names::NEERA_WILD_MAGE;
const RITUAL: &str = names::PSIONIC_RITUAL;
const ELMINSTER: &str = names::ELMINSTER;

const BOLT: &str = names::LIGHTNING_BOLT;
const COUNTERSPELL: &str = names::COUNTERSPELL;
const DIVINATION: &str = names::DIVINATION;
const PREORDAIN: &str = names::PREORDAIN;
const MIND_ROT: &str = names::MIND_ROT;
const TERROR: &str = names::TERROR;
const BEARS: &str = names::GRIZZLY_BEARS;
const IMP: &str = names::PUTRID_IMP;
const ICY: &str = names::ICY_MANIPULATOR;
const SPELLBOMB: &str = names::PYRITE_SPELLBOMB;
const PINGER: &str = names::PRODIGAL_SORCERER;
const HORROR: &str = names::FUME_SPITTER;
const ANGEL: &str = names::SERRA_ANGEL;

const ISLAND: &str = names::ISLAND;
const MOUNTAIN: &str = names::MOUNTAIN;
const FOREST: &str = names::FOREST;
const SWAMP: &str = names::SWAMP;
const THIRD: Player = Player(Seat::P2);

const THUNDER_SCENARIOS: &[Scenario] = &[
    Scenario::new("Storm King's Thunder copies the next spell as many times as its X")
        .interaction(&[BOLT])
        .hand(P0, &[THUNDER, BOLT, BOLT])
        .battlefield(P0, &[MOUNTAIN; 7])
        .actions(&[
            ME.casts(THUNDER),
            ME.x(2),
            Resolve,
            ME.casts(BOLT),
            ME.targets_player(THEM),
            Resolve,
            ME.targets_player(THEM),
            ME.targets_player(THEM),
            stack(3),
            Resolve,
            Resolve,
            Resolve,
            THEM.life(11),
            ME.casts(BOLT),
            ME.targets_player(THEM),
            Resolve,
            THEM.life(8),
        ]),
    Scenario::new("Storm King's Thunder with X of 0 makes no copy")
        .interaction(&[BOLT])
        .hand(P0, &[THUNDER, BOLT])
        .battlefield(P0, &[MOUNTAIN; 4])
        .actions(&[
            ME.casts(THUNDER),
            ME.x(0),
            Resolve,
            ME.casts(BOLT),
            ME.targets_player(THEM),
            stack(2),
            Resolve,
            stack(1),
            Resolve,
            THEM.life(17),
        ]),
];

/// Zevlor's ability has resolved, and a spell is still to be cast.
const fn zevlor(name: &'static str) -> Scenario {
    Scenario::new(name)
        .seats(3)
        .battlefield(P0, &[ZEVLOR, MOUNTAIN, SWAMP, SWAMP, SWAMP])
}

const ZEVLOR_SCENARIOS: &[Scenario] = &[
    zevlor("Zevlor copies a spell aimed at one opponent onto the other's creature")
        .interaction(&[BOLT, IMP])
        .hand(P0, &[BOLT])
        .battlefield(P1, &[BEARS])
        .battlefield(P2, &[BEARS, IMP])
        .actions(&[
            ME.activates(ZEVLOR, 0),
            Resolve,
            ME.casts(BOLT),
            ME.targets_player(THEM),
            stack(2),
            Resolve,
            // The player and their two creatures. A copy could target all three.
            ME.deciding(DecisionKind::ChooseObject, 3),
            ME.chooses(DecisionKind::ChooseObject, BEARS),
            stack(2),
            Resolve,
            THIRD.controls(BEARS, 0),
            THEM.controls(BEARS, 1),
            Resolve,
            THEM.life(17),
            THIRD.life(20),
        ]),
    zevlor("Zevlor copies a spell aimed at a creature onto the other opponent")
        .interaction(&[BOLT])
        .hand(P0, &[BOLT])
        .battlefield(P1, &[BEARS])
        .battlefield(P2, &[BEARS])
        .actions(&[
            ME.activates(ZEVLOR, 0),
            Resolve,
            ME.casts(BOLT),
            ME.targets(BEARS),
            Resolve,
            ME.chooses_player(THIRD),
            Resolve,
            Resolve,
            THIRD.life(17),
            THIRD.controls(BEARS, 1),
        ]),
    // Terror can't target the player, so choosing nothing stands for choosing them.
    zevlor("Zevlor makes no copy where the chosen player can't be its target")
        .interaction(&[TERROR])
        .hand(P0, &[TERROR])
        .battlefield(P1, &[BEARS])
        .battlefield(P2, &[BEARS])
        .actions(&[
            ME.activates(ZEVLOR, 0),
            Resolve,
            ME.casts(TERROR),
            ME.targets(BEARS),
            Resolve,
            ME.done_picking(),
            stack(1),
            Resolve,
            THIRD.controls(BEARS, 1),
        ]),
    zevlor("Zevlor copies nothing where the other opponent has no legal target")
        .interaction(&[TERROR, IMP])
        .hand(P0, &[TERROR])
        .battlefield(P1, &[BEARS])
        .battlefield(P2, &[IMP])
        .actions(&[
            ME.activates(ZEVLOR, 0),
            Resolve,
            ME.casts(TERROR),
            stack(2),
            Resolve,
            stack(1),
            Resolve,
            THIRD.controls(IMP, 1),
        ]),
    // The targeted creature's controller is not "another" opponent though it has left.
    zevlor("Zevlor remembers who controlled a target that died")
        .interaction(&[BOLT, IMP])
        .hand(P0, &[BOLT])
        .battlefield(P1, &[BEARS, IMP, MOUNTAIN])
        .hand(P1, &[BOLT])
        .battlefield(P2, &[BEARS, IMP])
        .actions(&[
            ME.activates(ZEVLOR, 0),
            Resolve,
            ME.casts(BOLT),
            ME.targets(BEARS),
            stack(2),
            THEM.casts(BOLT),
            THEM.targets(BEARS),
            Resolve,
            Resolve,
            ME.deciding(DecisionKind::ChooseObject, 3),
            ME.chooses(DecisionKind::ChooseObject, BEARS),
            Resolve,
            THIRD.controls(BEARS, 0),
            THEM.controls(IMP, 1),
        ]),
    // A spell aimed at its caster's own creature leaves the ability waiting for the next one.
    Scenario::new("Zevlor waits for a spell that targets an opponent")
        .interaction(&[BOLT])
        .seats(3)
        .hand(P0, &[BOLT, BOLT])
        .battlefield(P0, &[ZEVLOR, MOUNTAIN, MOUNTAIN, MOUNTAIN, MOUNTAIN])
        .actions(&[
            ME.activates(ZEVLOR, 0),
            Resolve,
            ME.casts(BOLT),
            ME.targets(ZEVLOR),
            Resolve,
            ME.has(Zone::Graveyard, ZEVLOR, 1),
            ME.casts(BOLT),
            ME.targets_player(THEM),
            Resolve,
            Resolve,
            Resolve,
            THEM.life(17),
            THIRD.life(17),
        ]),
    Scenario::new("Zevlor makes no copy in a game with one opponent")
        .interaction(&[BOLT])
        .battlefield(P0, &[ZEVLOR, MOUNTAIN, SWAMP, SWAMP])
        .hand(P0, &[BOLT])
        .actions(&[
            ME.activates(ZEVLOR, 0),
            Resolve,
            ME.casts(BOLT),
            ME.targets_player(THEM),
            stack(2),
            Resolve,
            stack(1),
            Resolve,
            THEM.life(17),
        ]),
];

const SLIME_SCENARIOS: &[Scenario] = &[
    Scenario::new("Green Slime destroys the artifact whose ability it counters")
        .interaction(&[ICY])
        .at(2, P1, TurnStep::PrecombatMain)
        .hand(P0, &[SLIME])
        .battlefield(P0, &[FOREST; 4])
        .battlefield(P1, &[ICY, ISLAND])
        .actions(&[
            THEM.activates(ICY, 0),
            THEM.targets(FOREST),
            ME.casts(SLIME),
            Resolve,
            stack(0),
            THEM.controls(ICY, 0),
            THEM.has(Zone::Graveyard, ICY, 1),
        ]),
    Scenario::new("Green Slime counters the ability of an artifact that has left")
        .interaction(&[SPELLBOMB])
        .at(2, P1, TurnStep::PrecombatMain)
        .hand(P0, &[SLIME])
        .battlefield(P0, &[FOREST; 3])
        .battlefield(P1, &[SPELLBOMB, MOUNTAIN])
        .actions(&[
            THEM.activates(SPELLBOMB, 0),
            THEM.targets_player(ME),
            ME.casts(SLIME),
            Resolve,
            stack(0),
            ME.life(20),
        ]),
    Scenario::new("Green Slime can't counter an ability of a creature that is no artifact")
        .interaction(&[PINGER])
        .at(2, P1, TurnStep::PrecombatMain)
        .hand(P0, &[SLIME])
        .battlefield(P0, &[FOREST; 3])
        .battlefield(P1, &[PINGER])
        .actions(&[
            THEM.activates(PINGER, 0),
            THEM.targets_player(ME),
            ME.casts(SLIME),
            Resolve,
            ME.life(19),
        ]),
];

/// Gale, a Lightning Bolt in hand and the mana for both spells.
const fn gale(name: &'static str) -> Scenario {
    Scenario::new(name)
        .interaction(&[BOLT, DIVINATION])
        .hand(P0, &[BOLT])
        .battlefield(P0, &[GALE, MOUNTAIN, ISLAND, ISLAND, ISLAND])
        .library(P0, &[ISLAND, ISLAND, ISLAND])
}

const GALE_SCENARIOS: &[Scenario] = &[
    gale("Gale casts a sorcery from the graveyard after an instant, and exiles it")
        .graveyard(P0, &[DIVINATION, BOLT])
        .actions(&[
            ME.casts(BOLT),
            ME.targets_player(THEM),
            ME.target_count(1),
            Resolve,
            ME.chooses(DecisionKind::CastOffer, DIVINATION),
            stack(2),
            Resolve,
            ME.has(Zone::Exile, DIVINATION, 1),
            ME.has_cards(Zone::Hand, 2),
            Resolve,
            THEM.life(17),
        ]),
    gale("Gale leaves the card in the graveyard when its controller declines")
        .graveyard(P0, &[DIVINATION])
        .actions(&[
            ME.casts(BOLT),
            ME.targets_player(THEM),
            ME.target_count(1),
            Resolve,
            ME.answers(DecisionKind::CastOffer, Pick::Pass),
            ME.has(Zone::Graveyard, DIVINATION, 1),
        ]),
    // The countered Lightning Bolt is still the instant that "the other type" is other than.
    gale("Gale casts the sorcery though the instant was countered first")
        .interaction(&[BOLT, DIVINATION])
        .graveyard(P0, &[DIVINATION])
        .battlefield(P1, &[ISLAND, ISLAND])
        .hand(P1, &[COUNTERSPELL])
        .actions(&[
            ME.casts(BOLT),
            ME.targets_player(THEM),
            ME.target_count(1),
            stack(2),
            THEM.casts(COUNTERSPELL),
            Resolve,
            Resolve,
            ME.chooses(DecisionKind::CastOffer, DIVINATION),
            Resolve,
            ME.has(Zone::Exile, DIVINATION, 1),
        ]),
    // The only card in the graveyard has the type of the spell that was cast.
    gale("Gale has no target among cards of the same type")
        .interaction(&[BOLT])
        .graveyard(P0, &[BOLT])
        .actions(&[
            ME.casts(BOLT),
            ME.targets_player(THEM),
            Resolve,
            stack(1),
            Resolve,
            THEM.life(17),
        ]),
];

const fn neera(name: &'static str) -> Scenario {
    Scenario::new(name)
        .interaction(&[BOLT, ANGEL])
        .hand(P0, &[BOLT, BOLT])
        .battlefield(P0, &[NEERA, MOUNTAIN, MOUNTAIN])
        .library(P0, &[ISLAND, ANGEL, FOREST])
}

const NEERA_SCENARIOS: &[Scenario] = &[
    neera("Neera puts the spell on the bottom and casts the nonland card revealed, once a turn")
        .actions(&[
            ME.casts(BOLT),
            ME.targets_player(THEM),
            Resolve,
            ME.yes(),
            ME.chooses(DecisionKind::CastOffer, ANGEL),
            stack(1),
            ME.has(Zone::Library, BOLT, 1),
            ME.has(Zone::Library, ISLAND, 1),
            ME.library_top(&[FOREST, BOLT, ISLAND]),
            Resolve,
            ME.controls(ANGEL, 1),
            THEM.life(20),
            ME.casts(BOLT),
            ME.targets_player(THEM),
            Resolve,
            stack(0),
            THEM.life(17),
        ]),
    neera("Neera's controller may keep the spell on the stack").actions(&[
        ME.casts(BOLT),
        ME.targets_player(THEM),
        Resolve,
        ME.no(),
        stack(1),
        ME.library_top(&[ISLAND, ANGEL, FOREST]),
        Resolve,
        THEM.life(17),
    ]),
    neera("Neera puts a card that is not cast on the bottom").actions(&[
        ME.casts(BOLT),
        ME.targets_player(THEM),
        Resolve,
        ME.yes(),
        ME.answers(DecisionKind::CastOffer, Pick::Pass),
        stack(0),
        ME.has(Zone::Library, ANGEL, 1),
        ME.library_top(&[FOREST, BOLT]),
    ]),
    // The spell is no longer on the stack, so nothing is put on the bottom.
    neera("Neera reveals nothing when the spell was countered first")
        .interaction(&[BOLT, ANGEL])
        .battlefield(P1, &[ISLAND, ISLAND])
        .hand(P1, &[COUNTERSPELL])
        .actions(&[
            ME.casts(BOLT),
            ME.targets_player(THEM),
            stack(2),
            ME.passes(),
            THEM.casts(COUNTERSPELL),
            Resolve,
            Resolve,
            stack(0),
            ME.has(Zone::Graveyard, BOLT, 1),
            ME.library_top(&[ISLAND, ANGEL, FOREST]),
        ]),
];

const RITUAL_SCENARIOS: &[Scenario] = &[
    // The third Horror is tapped, so the cost is paid twice at most.
    Scenario::new("Psionic Ritual taps two Horrors for two copies")
        .interaction(&[HORROR, BOLT, DIVINATION])
        .hand(P0, &[RITUAL])
        .battlefield(P0, &[ISLAND; 6])
        .permanents(
            P0,
            &[
                Permanent::new(HORROR),
                Permanent::new(HORROR),
                Permanent::new(HORROR).tapped(),
            ],
        )
        .library(P0, &[ISLAND, ISLAND, ISLAND])
        .graveyard(P0, &[DIVINATION])
        .graveyard(P1, &[BOLT, BOLT])
        .actions(&[
            ME.casts(RITUAL),
            ME.answers(DecisionKind::Mode, Pick::Number { n: 2 }),
            ME.targets(DIVINATION),
            ME.tapped(HORROR, 3),
            Resolve,
            ME.targets(BOLT),
            ME.targets(BOLT),
            stack(3),
            Resolve,
            ME.chooses(DecisionKind::CastOffer, BOLT),
            ME.targets_player(THEM),
            Resolve,
            THEM.life(17),
            THEM.has(Zone::Exile, BOLT, 1),
        ]),
    Scenario::new("Psionic Ritual is exiled though its copy is not cast")
        .interaction(&[BOLT, HORROR])
        .hand(P0, &[RITUAL])
        .battlefield(
            P0,
            &[ISLAND, ISLAND, ISLAND, ISLAND, ISLAND, ISLAND, HORROR],
        )
        .graveyard(P1, &[BOLT])
        .actions(&[
            ME.casts(RITUAL),
            ME.answers(DecisionKind::Mode, Pick::Number { n: 0 }),
            ME.tapped(HORROR, 0),
            Resolve,
            ME.answers(DecisionKind::CastOffer, Pick::Pass),
            stack(0),
            THEM.life(20),
            THEM.has(Zone::Exile, BOLT, 1),
            ME.has(Zone::Exile, RITUAL, 1),
        ]),
];

const ELMINSTER_SCENARIOS: &[Scenario] = &[
    // Preordain looks at two cards, so Divination costs {U} alone, and the next one costs {2}{U}.
    Scenario::new("Elminster lowers the next sorcery's cost by the cards a scry looked at")
        .interaction(&[PREORDAIN, DIVINATION])
        .hand(P0, &[PREORDAIN, DIVINATION, DIVINATION])
        .battlefield(P0, &[ELMINSTER, ISLAND, ISLAND, ISLAND, ISLAND])
        .library(P0, &[ISLAND, FOREST, SWAMP, ISLAND, ISLAND, ISLAND])
        .actions(&[
            ME.casts(PREORDAIN),
            Resolve,
            ME.done_picking(),
            ME.picks(ISLAND),
            stack(1),
            Resolve,
            ME.casts(DIVINATION),
            ME.tapped(ISLAND, 2),
            Resolve,
            ME.tapped(ISLAND, 2),
        ]),
    Scenario::new("Elminster counts only the cards that the library had to look at")
        .interaction(&[PREORDAIN, MIND_ROT])
        .hand(P0, &[PREORDAIN, MIND_ROT])
        .battlefield(P0, &[ELMINSTER, ISLAND, SWAMP, SWAMP, SWAMP])
        .library(P0, &[ISLAND])
        .actions(&[
            ME.casts(PREORDAIN),
            Resolve,
            ME.done_picking(),
            Resolve,
            ME.casts(MIND_ROT),
            ME.targets_player(THEM),
            ME.tapped(SWAMP, 2),
        ]),
    Scenario::new("Elminster makes a Faerie Dragon for each point of the exiled card's mana value")
        .interaction(&[ANGEL])
        .battlefield(P0, &[ELMINSTER])
        .library(P0, &[ANGEL, ISLAND])
        .actions(&[
            ME.activates(ELMINSTER, 2),
            Resolve,
            ME.has(Zone::Exile, ANGEL, 1),
            ME.controls("Faerie Dragon Token", 5),
        ]),
    Scenario::new("Elminster makes no Faerie Dragon for an exiled land")
        .battlefield(P0, &[ELMINSTER])
        .library(P0, &[ISLAND, ISLAND])
        .actions(&[
            ME.activates(ELMINSTER, 2),
            Resolve,
            ME.has(Zone::Exile, ISLAND, 1),
            ME.controls("Faerie Dragon Token", 0),
        ]),
];

pub const BY_CARD: &[(&str, &[Scenario])] = &[
    (THUNDER, THUNDER_SCENARIOS),
    (ZEVLOR, ZEVLOR_SCENARIOS),
    (SLIME, SLIME_SCENARIOS),
    (GALE, GALE_SCENARIOS),
    (NEERA, NEERA_SCENARIOS),
    (RITUAL, RITUAL_SCENARIOS),
    (ELMINSTER, ELMINSTER_SCENARIOS),
];
