//! Energy: a replacement that adds one to what a player would get, and a count of the energy a
//! player paid or lost this turn. A payment of one or more energy as a spell resolves.

use vellum_engine::state::CounterKind;
use vellum_engine::{DecisionKind, TurnStep, Zone};
use vellum_scenario::{P0, P1, P2, Pick, Scenario};
use vellum_scenario_types::{Action, Counters, ME, Player, Resolve, THEM, advance_to};

use super::multiplayer::{ADELINE, POD, REKI, URZA};
use crate::names;

const GENERATORIUM: &str = names::IZZET_GENERATORIUM;
const REFINERY: &str = names::AETHER_REFINERY;
const AETHERBORN: &str = "Aetherborn Token";
const AMULET: &str = names::UNSTABLE_AMULET;
const DESTRUCTION: &str = names::LOCALIZED_DESTRUCTION;
const PLAINS: &str = names::PLAINS;
/// Creatures with power 1, 2 and 3.
const ELVES: &str = names::LLANOWAR_ELVES;
const BEARS: &str = names::GRIZZLY_BEARS;
const WATCHWOLF: &str = names::WATCHWOLF;

const fn energy(count: u32) -> &'static [Counters] {
    match count {
        2 => &[Counters {
            kind: CounterKind::Energy,
            count: 2,
        }],
        _ => &[Counters {
            kind: CounterKind::Energy,
            count: 4,
        }],
    }
}

const fn has_energy(count: u32) -> Action {
    ME.player_counters(CounterKind::Energy, count)
}

/// Player 0 casts Unstable Amulet, whose trigger says "you get {E}{E}".
const fn gets_two(name: &'static str, permanents: &'static [&'static str]) -> Scenario {
    Scenario::new(name)
        .battlefield(P0, permanents)
        .hand(P0, &[AMULET])
        .interaction(&[AMULET])
}

/// "If you would get one or more {E}, you get that many plus one {E} instead." Each such effect
/// applies once to the event ([CR 614.5]): "A replacement effect doesn't invoke itself
/// repeatedly; it gets only one opportunity to affect an event or any modified events that may
/// replace that event."
///
/// [CR 614.5]: https://yawgatog.com/resources/magic-rules/#R6145
const PLUS_ONE: &[Scenario] = &[
    gets_two(
        "Two energy become three with a Generatorium",
        &[GENERATORIUM, names::MOUNTAIN, names::MOUNTAIN],
    )
    .actions(&[ME.casts(AMULET), Resolve, Resolve, has_energy(3)]),
    gets_two(
        "Two energy become four with two Generatoriums",
        &[GENERATORIUM, GENERATORIUM, names::MOUNTAIN, names::MOUNTAIN],
    )
    .actions(&[ME.casts(AMULET), Resolve, Resolve, has_energy(4)]),
    Scenario::new("An opponent's Generatorium adds no energy to yours")
        .battlefield(P0, &[names::MOUNTAIN; 2])
        .battlefield(P1, &[GENERATORIUM])
        .hand(P0, &[AMULET])
        .interaction(&[AMULET])
        .actions(&[ME.casts(AMULET), Resolve, Resolve, has_energy(2)]),
];

/// "Activate only if you've paid or lost four or more {E} this turn." counts every payment of the
/// turn, those made before the Generatorium entered too.
const SPENT_FOUR: &[Scenario] = &[
    Scenario::new("Two payments of two energy let the Generatorium draw a card")
        .battlefield(P0, &[GENERATORIUM, AMULET, AMULET])
        .player_counters(P0, energy(4))
        .interaction(&[AMULET])
        .library(P0, &[names::ISLAND; 6])
        .actions(&[
            ME.can_activate(GENERATORIUM, false),
            ME.activates(AMULET, 2),
            Resolve,
            has_energy(2),
            ME.can_activate(GENERATORIUM, false),
            ME.activates(AMULET, 2),
            // The energy is paid as the ability is activated, before it resolves.
            has_energy(0),
            ME.can_activate(GENERATORIUM, true),
            Resolve,
            ME.activates(GENERATORIUM, 1),
            Resolve,
            ME.has_cards(Zone::Hand, 1),
        ]),
    Scenario::new("Energy paid before the Generatorium entered counts")
        .battlefield(P0, &[AMULET, AMULET, names::ISLAND, names::MOUNTAIN])
        .hand(P0, &[GENERATORIUM])
        .player_counters(P0, energy(4))
        .interaction(&[AMULET])
        .library(P0, &[names::ISLAND; 6])
        .actions(&[
            ME.activates(AMULET, 2),
            Resolve,
            ME.activates(AMULET, 2),
            Resolve,
            ME.casts(GENERATORIUM),
            Resolve,
            ME.activates(GENERATORIUM, 1),
            Resolve,
            ME.has_cards(Zone::Hand, 1),
        ]),
    Scenario::new("Energy paid this turn does not count on the next")
        .battlefield(P0, &[GENERATORIUM, AMULET, AMULET])
        .player_counters(P0, energy(4))
        .interaction(&[AMULET])
        .library(P0, &[names::ISLAND; 6])
        .library(P1, &[names::ISLAND; 6])
        .actions(&[
            ME.activates(AMULET, 2),
            Resolve,
            ME.activates(AMULET, 2),
            Resolve,
            ME.can_activate(GENERATORIUM, true),
            advance_to(3, TurnStep::PrecombatMain),
            ME.can_activate(GENERATORIUM, false),
        ]),
    Scenario::new("Energy an opponent paid does not count")
        .battlefield(P0, &[AMULET, AMULET])
        .battlefield(P1, &[GENERATORIUM, names::MOUNTAIN])
        // To have priority: an instant to cast with it.
        .hand(P1, &[names::LIGHTNING_BOLT])
        .player_counters(P0, energy(4))
        .interaction(&[AMULET, names::LIGHTNING_BOLT])
        .library(P0, &[names::ISLAND; 6])
        .actions(&[
            ME.activates(AMULET, 2),
            Resolve,
            ME.activates(AMULET, 2),
            has_energy(0),
            THEM.can_activate(GENERATORIUM, false),
        ]),
];

/// `player` pays `n` energy, where 0 declines.
const fn pays(player: Player, n: u64) -> Action {
    player.answers(DecisionKind::Mode, Pick::Number { n })
}

/// "You get {E}, then you may pay one or more {E}. If you do, each creature you control with power
/// equal to the amount of {E} paid this way gains indestructible until end of turn. Destroy all
/// creatures." The payment may use energy saved earlier, and a player who pays nothing gets no
/// indestructible creature, though the creatures are destroyed all the same ([CR 608.2c]): "The
/// controller of the spell or ability follows its instructions in the order written."
///
/// [CR 608.2c]: https://yawgatog.com/resources/magic-rules/#R6082c
const ONE_OR_MORE: &[Scenario] = &[
    Scenario::new("Two of three energy save each creature of yours with power 2")
        .battlefield(
            P0,
            &[
                PLAINS, PLAINS, PLAINS, PLAINS, PLAINS, ELVES, BEARS, BEARS, WATCHWOLF,
            ],
        )
        .battlefield(P1, &[BEARS])
        .player_counters(P0, energy(2))
        .hand(P0, &[DESTRUCTION])
        .interaction(&[ELVES])
        .actions(&[
            ME.casts(DESTRUCTION),
            Resolve,
            pays(ME, 2),
            has_energy(1),
            ME.controls(ELVES, 0),
            ME.controls(BEARS, 2),
            ME.controls(WATCHWOLF, 0),
            THEM.controls(BEARS, 0),
        ]),
    Scenario::new("Paying no energy keeps it and saves no creature")
        .battlefield(
            P0,
            &[
                PLAINS,
                PLAINS,
                PLAINS,
                PLAINS,
                PLAINS,
                ELVES,
                names::ORNITHOPTER,
            ],
        )
        .battlefield(P1, &[BEARS])
        .hand(P0, &[DESTRUCTION])
        .interaction(&[ELVES])
        .actions(&[
            ME.casts(DESTRUCTION),
            Resolve,
            pays(ME, 0),
            has_energy(1),
            ME.controls(ELVES, 0),
            // Its power is 0, the amount paid, but nothing was paid.
            ME.controls(names::ORNITHOPTER, 0),
            THEM.controls(BEARS, 0),
        ]),
    Scenario::new("Two Generatoriums let Localized Destruction save a creature with power 3")
        .battlefield(
            P0,
            &[
                PLAINS,
                PLAINS,
                PLAINS,
                PLAINS,
                PLAINS,
                GENERATORIUM,
                GENERATORIUM,
                ELVES,
                WATCHWOLF,
            ],
        )
        .hand(P0, &[DESTRUCTION])
        .interaction(&[GENERATORIUM, ELVES])
        .actions(&[
            ME.casts(DESTRUCTION),
            Resolve,
            pays(ME, 3),
            has_energy(0),
            ME.controls(ELVES, 0),
            ME.controls(WATCHWOLF, 1),
        ]),
    Scenario::new("With Solemnity there is no energy to pay and every creature dies")
        .battlefield(P0, &[PLAINS, PLAINS, PLAINS, PLAINS, PLAINS, ELVES])
        .battlefield(P1, &[names::SOLEMNITY, BEARS])
        .hand(P0, &[DESTRUCTION])
        .interaction(&[names::SOLEMNITY, ELVES])
        .actions(&[
            ME.casts(DESTRUCTION),
            Resolve,
            has_energy(0),
            ME.controls(ELVES, 0),
            THEM.controls(BEARS, 0),
        ]),
    POD.titled("Energy saves no creature of either opponent")
        .interaction(&[ELVES, ADELINE, URZA, REKI])
        .battlefield(P0, &[PLAINS, PLAINS, PLAINS, PLAINS, PLAINS, ELVES])
        .battlefield(P1, &[ELVES])
        .battlefield(P2, &[ELVES])
        .hand(P0, &[DESTRUCTION])
        .actions(&[
            ME.casts(DESTRUCTION),
            Resolve,
            pays(ME, 1),
            has_energy(0),
            ME.controls(ELVES, 1),
            Player(P1).controls(ELVES, 0),
            Player(P2).controls(ELVES, 0),
        ]),
];

/// "If you would get one or more {E}, you get twice that many {E} instead" and "{T}: You get {E},
/// then you may pay one or more {E}. If you do, create an X/X black Aetherborn creature token,
/// where X is the amount of {E} paid this way." The replacement doubles energy gained, never
/// energy paid, and two Refineries double twice ([CR 614.1a], [CR 614.5]).
///
/// [CR 614.1a]: https://yawgatog.com/resources/magic-rules/#R6141a
/// [CR 614.5]: https://yawgatog.com/resources/magic-rules/#R6145
const DOUBLED_AND_TOKEN: &[Scenario] = &[
    Scenario::new(
        "Aether Refinery doubles gained energy and builds a token from a partial payment",
    )
    .battlefield(P0, &[REFINERY])
    .player_counters(P0, energy(2))
    .actions(&[
        ME.activates(REFINERY, 1),
        Resolve,
        pays(ME, 3),
        has_energy(1),
        ME.controls(AETHERBORN, 1),
        ME.token_pt(AETHERBORN, 3, 3),
    ]),
    Scenario::new("Two Aether Refineries quadruple one energy to four")
        .battlefield(P0, &[REFINERY, REFINERY])
        .actions(&[
            ME.activates(REFINERY, 1),
            Resolve,
            pays(ME, 4),
            has_energy(0),
            ME.controls(AETHERBORN, 1),
            ME.token_pt(AETHERBORN, 4, 4),
        ]),
    Scenario::new(
        "Declining Aether Refinery's payment keeps the doubled energy and makes no token",
    )
    .battlefield(P0, &[REFINERY])
    .actions(&[
        ME.activates(REFINERY, 1),
        Resolve,
        pays(ME, 0),
        has_energy(2),
        ME.controls(AETHERBORN, 0),
    ]),
    Scenario::new("With Solemnity Aether Refinery gives no energy and makes no token")
        .battlefield(P0, &[REFINERY])
        .battlefield(P1, &[names::SOLEMNITY])
        .interaction(&[names::SOLEMNITY])
        .actions(&[
            ME.activates(REFINERY, 1),
            Resolve,
            has_energy(0),
            ME.controls(AETHERBORN, 0),
        ]),
    Scenario::new("An opponent's Aether Refinery does not double your energy")
        .battlefield(P0, &[names::MOUNTAIN; 2])
        .battlefield(P1, &[REFINERY])
        .hand(P0, &[AMULET])
        .interaction(&[AMULET])
        .actions(&[ME.casts(AMULET), Resolve, Resolve, has_energy(2)]),
    POD.titled(
        "Aether Refinery doubles its controller's energy and builds one token in three seats",
    )
    .interaction(&[ADELINE, URZA, REKI])
    .battlefield(P0, &[REFINERY])
    .actions(&[
        ME.activates(REFINERY, 1),
        Resolve,
        pays(ME, 2),
        has_energy(0),
        ME.controls(AETHERBORN, 1),
        ME.token_pt(AETHERBORN, 2, 2),
        Player(P1).controls(AETHERBORN, 0),
        Player(P2).controls(AETHERBORN, 0),
    ]),
];

pub(crate) static BY_CARD: &[(&str, &[Scenario])] = &[
    (GENERATORIUM, PLUS_ONE),
    (GENERATORIUM, SPENT_FOUR),
    (DESTRUCTION, ONE_OR_MORE),
    (REFINERY, DOUBLED_AND_TOKEN),
];
