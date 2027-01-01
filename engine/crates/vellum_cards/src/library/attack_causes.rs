//! What attacked, was tapped or dealt damage, and whose it was: an ability that triggers again for
//! your own attackers ([`vellum_card::TriggerCause::ControlledCreatureAttacking`]), an ability
//! about the player who cast the spell that grants it
//! ([`vellum_card::Trigger::DEALS_DAMAGE_TO_THE_CASTER`]), creatures tapped together for each
//! opponent ([`vellum_card::JointChoice::TapOneForEach`]), and an opponent who attacks another.

use vellum_card::CounterKind;
use vellum_engine::{DecisionKind, TurnStep, Zone};
use vellum_scenario::{Action, P0, P1, P2, Permanent, Pick, Scenario};
use vellum_scenario_types::{ME, Player, Resolve, THEM, advance_to, stack};

use crate::names;

const WULFGAR: &str = names::WULFGAR_OF_ICEWIND_DALE;
const ISSHIN: &str = names::ISSHIN_TWO_HEAVENS_AS_ONE;
const RECKONING: &str = names::BLOOD_RECKONING;
const REBUKE: &str = names::HELLISH_REBUKE;
const TWINCAST: &str = names::TWINCAST;
const COMMANDEER: &str = names::COMMANDEER;
const UNSUMMON: &str = names::UNSUMMON;
const NIHILOOR: &str = names::NIHILOOR;
const PILGRIMAGE: &str = names::DEEPROOT_PILGRIMAGE;
const CLOUDSHIFT: &str = names::CLOUDSHIFT;
const KARAZIKAR: &str = names::KARAZIKAR_THE_EYE_TYRANT;
const CHAMPION: &str = names::DRAGONBORN_CHAMPION;
const RHODA: &str = names::RHODA_GEIST_AVENGER;
const TREASON: &str = names::ACT_OF_TREASON;
/// A 2/2.
const BEARS: &str = names::GRIZZLY_BEARS;
/// A 3/3.
const WATCHWOLF: &str = names::WATCHWOLF;
/// A 2/1 Merfolk with flying.
const SKYDIVER: &str = names::THIEVING_SKYDIVER;
const SWAMP: &str = names::SWAMP;
const ISLAND: &str = names::ISLAND;
const FOREST: &str = names::FOREST;

/// The third player of a three-seat game.
const THIRD: Player = Player(P2);

const fn at(attacker: Player, defender: Player) -> Action {
    attacker.answers(
        DecisionKind::AttackTarget,
        Pick::Player {
            player: defender.seat(),
        },
    )
}

const ATTACKING_AGAIN: &[Scenario] = &[
    Scenario::new("Wulfgar of Icewind Dale's own attack triggers its melee twice")
        .battlefield(P0, &[WULFGAR])
        .actions(&[
            ME.attacks_with(WULFGAR),
            stack(2),
            Resolve,
            Resolve,
            ME.pt(WULFGAR, 6, 6),
        ]),
    Scenario::new("Wulfgar and Isshin each have an ability trigger one more time")
        .interaction(&[ISSHIN])
        .battlefield(P0, &[WULFGAR])
        .permanents(P0, &[Permanent::new(ISSHIN).tapped()])
        .actions(&[
            ME.attacks_with(WULFGAR),
            stack(3),
            Resolve,
            Resolve,
            Resolve,
            ME.pt(WULFGAR, 7, 7),
        ]),
    // The ability is yours, but the creature whose attack caused it is not.
    Scenario::new("An opponent's creature attacking triggers your ability once with Wulfgar")
        .interaction(&[RECKONING])
        .at(1, P1, TurnStep::BeginningOfCombat)
        .battlefield(P0, &[WULFGAR, RECKONING])
        .battlefield(P1, &[BEARS])
        .actions(&[THEM.attacks_with(BEARS), stack(1), Resolve, THEM.life(19)]),
];

/// The opponent's turn, with creatures to attack with and Hellish Rebuke in hand.
const REBUKED: Scenario = Scenario::new("Hellish Rebuke before an attack")
    .at(1, P1, TurnStep::BeginningOfCombat)
    .battlefield(P0, &[SWAMP; 6])
    .hand(P0, &[REBUKE])
    .battlefield(P1, &[BEARS, WATCHWOLF]);

const REBUKING: &[Scenario] = &[
    REBUKED
        .titled("Hellish Rebuke has only the permanent that dealt you damage sacrificed")
        .actions(&[
            ME.casts(REBUKE),
            THEM.attacks_with(BEARS),
            THEM.done_attacking(),
            advance_to(1, TurnStep::CombatDamage),
            stack(1),
            Resolve,
            ME.life(18),
            THEM.life(18),
            THEM.has(Zone::Graveyard, BEARS, 1),
            THEM.controls(WATCHWOLF, 1),
        ]),
    REBUKED
        .titled("Two Hellish Rebukes trigger apart, and the second still costs life")
        .hand(P0, &[REBUKE, REBUKE])
        .actions(&[
            ME.casts(REBUKE),
            Resolve,
            THEM.passes(),
            ME.casts(REBUKE),
            THEM.attacks_with(BEARS),
            THEM.done_attacking(),
            advance_to(1, TurnStep::CombatDamage),
            stack(2),
            Resolve,
            THEM.has(Zone::Graveyard, BEARS, 1),
            Resolve,
            THEM.life(16),
        ]),
    // The copy was not cast, so what it grants is about nobody (CR 707.10).
    Scenario::new("A copy of Hellish Rebuke grants an ability that never triggers")
        .interaction(&[TWINCAST])
        .at(1, P1, TurnStep::BeginningOfCombat)
        .battlefield(P0, &[SWAMP, SWAMP, SWAMP, ISLAND, ISLAND])
        .hand(P0, &[REBUKE, TWINCAST])
        .battlefield(P1, &[BEARS])
        .actions(&[
            ME.casts(REBUKE),
            ME.casts(TWINCAST),
            THEM.attacks_with(BEARS),
            advance_to(1, TurnStep::CombatDamage),
            stack(1),
            Resolve,
            THEM.life(18),
        ]),
    // P1 casts it and P0 takes it, so the permanents of P0's opponents gain an ability about P1.
    Scenario::new("A Hellish Rebuke that another player takes is still about who cast it")
        .seats(3)
        .interaction(&[COMMANDEER])
        .at(1, P2, TurnStep::BeginningOfCombat)
        .battlefield(P0, &[ISLAND; 7])
        .hand(P0, &[COMMANDEER])
        .battlefield(P1, &[SWAMP; 3])
        .hand(P1, &[REBUKE])
        .battlefield(P2, &[BEARS, WATCHWOLF])
        .actions(&[
            THEM.casts(REBUKE),
            ME.casts(COMMANDEER),
            THIRD.attacks_with(BEARS),
            at(THIRD, ME),
            THIRD.attacks_with(WATCHWOLF),
            at(THIRD, THEM),
            advance_to(1, TurnStep::CombatDamage),
            stack(1),
            Resolve,
            THIRD.life(18),
            THIRD.controls(BEARS, 1),
            THIRD.has(Zone::Graveyard, WATCHWOLF, 1),
        ]),
    Scenario::new("A permanent gone before Hellish Rebuke's ability resolves still costs life")
        .interaction(&[UNSUMMON])
        .at(1, P1, TurnStep::BeginningOfCombat)
        .battlefield(P0, &[SWAMP, SWAMP, SWAMP])
        .hand(P0, &[REBUKE])
        .battlefield(P1, &[BEARS, ISLAND])
        .hand(P1, &[UNSUMMON])
        .actions(&[
            THEM.passes(),
            ME.casts(REBUKE),
            Resolve,
            THEM.passes(),
            THEM.attacks_with(BEARS),
            advance_to(1, TurnStep::CombatDamage),
            stack(1),
            THEM.casts(UNSUMMON),
            Resolve,
            Resolve,
            THEM.life(18),
            THEM.has(Zone::Hand, BEARS, 1),
        ]),
];

/// Nihiloor cast by a player of three, each opponent with a creature.
const THREE_SEATS: Scenario = Scenario::new("Nihiloor against two opponents")
    .seats(3)
    .battlefield(P1, &[BEARS])
    .battlefield(P2, &[WATCHWOLF])
    .hand(P0, &[NIHILOOR]);

/// A 0/2 with a -1/-1 counter.
const WEAKENED: Permanent = Permanent::new(names::ORNITHOPTER).counters(CounterKind::MinusOne, 1);

const TAPPING: &[Scenario] = &[
    THREE_SEATS
        .titled("Nihiloor taps a different creature for each opponent")
        .battlefield(
            P0,
            &[
                ISLAND,
                ISLAND,
                SWAMP,
                SWAMP,
                names::PLAINS,
                names::ORNITHOPTER,
                names::CRAW_WURM,
            ],
        )
        .actions(&[
            ME.casts(NIHILOOR),
            Resolve,
            Resolve,
            ME.picks_up_to(names::CRAW_WURM),
            // The Ornithopter and Nihiloor are left for the third player.
            ME.deciding(DecisionKind::ChooseUpTo, 3),
            ME.picks_up_to(NIHILOOR),
            ME.tapped(names::CRAW_WURM, 1),
            ME.tapped(NIHILOOR, 1),
            ME.chooses(DecisionKind::TriggerOrder, NIHILOOR),
            stack(2),
            Resolve,
            Resolve,
            ME.controls(BEARS, 1),
            ME.controls(WATCHWOLF, 1),
        ]),
    // The second of the two questions is left open, so that a client can show it after the first.
    THREE_SEATS
        .titled("Nihiloor asks about each opponent in turn")
        .battlefield(
            P0,
            &[
                ISLAND,
                ISLAND,
                SWAMP,
                SWAMP,
                names::PLAINS,
                names::ORNITHOPTER,
                names::CRAW_WURM,
            ],
        )
        .actions(&[
            ME.casts(NIHILOOR),
            Resolve,
            Resolve,
            ME.picks_up_to(names::CRAW_WURM),
            ME.deciding(DecisionKind::ChooseUpTo, 3),
        ]),
    // "One or more" Merfolk becoming tapped is one event though each is tapped for another player.
    THREE_SEATS
        .titled("The creatures Nihiloor has tapped become tapped at once")
        .interaction(&[PILGRIMAGE])
        .battlefield(
            P0,
            &[
                ISLAND,
                ISLAND,
                SWAMP,
                SWAMP,
                names::PLAINS,
                PILGRIMAGE,
                SKYDIVER,
                SKYDIVER,
            ],
        )
        .actions(&[
            ME.casts(NIHILOOR),
            Resolve,
            Resolve,
            ME.picks_up_to(SKYDIVER),
            ME.picks_up_to(SKYDIVER),
            ME.tapped(SKYDIVER, 2),
            ME.chooses(DecisionKind::TriggerOrder, PILGRIMAGE),
            ME.chooses(DecisionKind::TriggerOrder, NIHILOOR),
            // One ability of Deeproot Pilgrimage makes one token. Of the two opponents only the first
            // has a creature that is weak enough.
            ME.controls("Merfolk Token", 1),
            ME.controls(BEARS, 1),
            THIRD.controls(WATCHWOLF, 1),
        ]),
    // -1 is at most -1, and 0 is not (see CR 107.1b).
    Scenario::new("A creature with negative power tapped for Nihiloor takes one no stronger")
        .battlefield(P0, &[ISLAND, ISLAND, SWAMP, SWAMP, names::PLAINS])
        .permanents(P0, &[WEAKENED])
        .hand(P0, &[NIHILOOR])
        .battlefield(P1, &[BEARS])
        .permanents(P1, &[WEAKENED])
        .actions(&[
            ME.casts(NIHILOOR),
            Resolve,
            Resolve,
            ME.picks_up_to(names::ORNITHOPTER),
            stack(1),
            Resolve,
            ME.controls(names::ORNITHOPTER, 2),
            THEM.controls(BEARS, 1),
        ]),
    Scenario::new("Declining to tap a creature for Nihiloor takes nothing")
        .battlefield(P0, &[ISLAND, ISLAND, SWAMP, SWAMP, names::PLAINS])
        .hand(P0, &[NIHILOOR])
        .battlefield(P1, &[BEARS])
        .actions(&[
            ME.casts(NIHILOOR),
            Resolve,
            Resolve,
            ME.done_picking(),
            stack(0),
            THEM.controls(BEARS, 1),
        ]),
    // The tapped creature is read as it last was, and Nihiloor is still yours.
    Scenario::new("The creature tapped for Nihiloor may leave before the target is taken")
        .interaction(&[UNSUMMON])
        .battlefield(
            P0,
            &[ISLAND, ISLAND, SWAMP, SWAMP, names::PLAINS, WATCHWOLF],
        )
        .hand(P0, &[NIHILOOR])
        .battlefield(P1, &[BEARS, ISLAND])
        .hand(P1, &[UNSUMMON])
        .actions(&[
            ME.casts(NIHILOOR),
            Resolve,
            Resolve,
            ME.picks_up_to(WATCHWOLF),
            stack(1),
            THEM.casts(UNSUMMON),
            THEM.targets(WATCHWOLF),
            Resolve,
            ME.controls(BEARS, 1),
        ]),
    // The Nihiloor that returns is a new object, so its first ability takes nothing for it.
    Scenario::new("A Nihiloor blinked before its ability resolves takes nothing")
        .interaction(&[CLOUDSHIFT])
        .battlefield(
            P0,
            &[
                ISLAND,
                ISLAND,
                SWAMP,
                SWAMP,
                names::PLAINS,
                names::PLAINS,
                WATCHWOLF,
            ],
        )
        .hand(P0, &[NIHILOOR, CLOUDSHIFT])
        .battlefield(P1, &[BEARS])
        .actions(&[
            ME.casts(NIHILOOR),
            Resolve,
            Resolve,
            ME.picks_up_to(WATCHWOLF),
            stack(1),
            ME.casts(CLOUDSHIFT),
            ME.targets(NIHILOOR),
            Resolve,
            // The new Nihiloor's own ability has only itself to tap.
            Resolve,
            ME.done_picking(),
            Resolve,
            THEM.controls(BEARS, 1),
        ]),
    Scenario::new("Attacking with a borrowed creature drains its owner with Nihiloor")
        .interaction(&[TREASON])
        .battlefield(
            P0,
            &[
                NIHILOOR,
                names::MOUNTAIN,
                names::MOUNTAIN,
                names::MOUNTAIN,
                WATCHWOLF,
            ],
        )
        .hand(P0, &[TREASON])
        .battlefield(P1, &[BEARS])
        .actions(&[
            ME.casts(TREASON),
            ME.targets(BEARS),
            Resolve,
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(BEARS),
            ME.attacks_with(WATCHWOLF),
            ME.done_attacking(),
            stack(1),
            Resolve,
            ME.life(22),
            THEM.life(18),
        ]),
];

/// The turn of the second of three players, whose creature may attack either of the others.
const THEIR_ATTACK: Scenario = Scenario::new("an attack among three players")
    .seats(3)
    .at(1, P1, TurnStep::BeginningOfCombat)
    .battlefield(P0, &[KARAZIKAR])
    .battlefield(P1, &[BEARS])
    .library(P0, &[FOREST, FOREST])
    .library(P1, &[FOREST, FOREST])
    .library(P2, &[FOREST, FOREST]);

const ATTACKING_ANOTHER: &[Scenario] = &[
    THEIR_ATTACK
        .titled("Karazikar rewards you and an opponent who attacks another one")
        .actions(&[
            THEM.attacks_with(BEARS),
            at(THEM, THIRD),
            stack(1),
            Resolve,
            ME.life(19),
            ME.has(Zone::Hand, FOREST, 1),
            THEM.life(19),
            THEM.has(Zone::Hand, FOREST, 1),
            THIRD.life(20),
            THIRD.has(Zone::Hand, FOREST, 0),
        ]),
    THEIR_ATTACK
        .titled("Karazikar does nothing as an opponent attacks you")
        .actions(&[THEM.attacks_with(BEARS), at(THEM, ME), stack(0)]),
    Scenario::new("Karazikar taps a creature of the player you attack")
        .battlefield(P0, &[KARAZIKAR])
        .battlefield(P1, &[BEARS])
        .actions(&[
            ME.attacks_with(KARAZIKAR),
            stack(1),
            Resolve,
            THEM.tapped(BEARS, 1),
        ]),
];

const DAMAGING: &[Scenario] = &[
    Scenario::new("Two sources that deal 5 damage together draw nothing with Dragonborn Champion")
        .battlefield(P0, &[CHAMPION, BEARS, WATCHWOLF])
        .library(P0, &[FOREST, FOREST])
        .actions(&[
            ME.attacks_with(BEARS),
            ME.attacks_with(WATCHWOLF),
            ME.done_attacking(),
            advance_to(1, TurnStep::PostcombatMain),
            THEM.life(15),
            ME.has(Zone::Hand, FOREST, 0),
        ]),
    Scenario::new("5 damage from an opponent's source draws nothing with Dragonborn Champion")
        .at(1, P1, TurnStep::BeginningOfCombat)
        .permanents(P0, &[Permanent::new(CHAMPION).tapped()])
        .battlefield(P1, &[names::CRAW_WURM])
        .library(P0, &[FOREST, FOREST])
        .actions(&[
            THEM.attacks_with(names::CRAW_WURM),
            advance_to(1, TurnStep::PostcombatMain),
            ME.life(14),
            ME.has(Zone::Hand, FOREST, 0),
        ]),
];

const TAPPED: &[Scenario] =
    &[
        Scenario::new("An opponent's creature tapped to attack gives Rhoda no counter")
            .at(1, P1, TurnStep::BeginningOfCombat)
            .battlefield(P0, &[RHODA])
            .battlefield(P1, &[BEARS])
            .actions(&[
                THEM.attacks_with(BEARS),
                stack(0),
                ME.counters(RHODA, CounterKind::PlusOne, 0),
            ]),
    ];

pub(crate) static BY_CARD: &[(&str, &[Scenario])] = &[
    (WULFGAR, ATTACKING_AGAIN),
    (REBUKE, REBUKING),
    (NIHILOOR, TAPPING),
    (KARAZIKAR, ATTACKING_ANOTHER),
    (CHAMPION, DAMAGING),
    (RHODA, TAPPED),
];
