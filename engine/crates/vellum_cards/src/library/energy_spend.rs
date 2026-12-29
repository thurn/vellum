//! Spending energy and passing the amount paid to the next effect ([CR 107.14], [CR 603.12]),
//! doubling each kind of counter on a player or permanent ([CR 701.10e]), and paying energy as an
//! alternative cost for permanent spells ([CR 118.9]), reconfigure ([CR 702.151a]) and unearth
//! ([CR 702.84a]).
//!
//! [CR 107.14]: https://yawgatog.com/resources/magic-rules/#R10714
//! [CR 118.9]: https://yawgatog.com/resources/magic-rules/#R1189
//! [CR 603.12]: https://yawgatog.com/resources/magic-rules/#R60312
//! [CR 701.10e]: https://yawgatog.com/resources/magic-rules/#R70110e
//! [CR 702.151a]: https://yawgatog.com/resources/magic-rules/#R702151a
//! [CR 702.84a]: https://yawgatog.com/resources/magic-rules/#R70284a

use vellum_engine::card::{Castings, FaceIx};
use vellum_engine::state::CounterKind::{Energy, PlusOne, Poison};
use vellum_engine::{DecisionKind, TurnStep, Zone};
use vellum_scenario::{Action, P0, P1, Permanent, Pick, Scenario};
use vellum_scenario_types::{Counters, ME, Player, Resolve, THEM, advance_to};

use crate::names;

const AMPLIFIER: &str = names::AETHERIC_AMPLIFIER;
const CONDUIT: &str = names::AETHERFLUX_CONDUIT;
const NISSA: &str = names::NISSA_WORLDSOUL_SPEAKER;
const PIA: &str = names::PIA_NALAAR_CHIEF_MECHANIC;
const AETHERHOOD: &str = names::RAMPAGING_AETHERHOOD;
const AETHERKITE: &str = names::TERRITORIAL_AETHERKITE;
const BEARS: &str = names::GRIZZLY_BEARS;
const GIANT: &str = names::HILL_GIANT;
const MURDER: &str = names::MURDER;
const RIPPER: &str = names::RAZORFIELD_RIPPER;
const COLOSSUS: &str = names::SALVATION_COLOSSUS;

const fn energy(count: u8) -> Counters {
    Counters {
        kind: Energy,
        count,
    }
}

const fn poison(count: u8) -> Counters {
    Counters {
        kind: Poison,
        count,
    }
}

/// `player` casts `card` for the energy alternative cost Nissa grants.
const fn for_energy(player: Player, card: &'static str) -> Action {
    Action::Cast {
        player: player.seat(),
        card,
        face: FaceIx::FRONT,
        costs: Castings::NONE.with_keyed(2),
    }
}

/// Aetheric Amplifier doubles each kind of counter on a permanent (mode 1) or on you (mode 2),
/// snapshotting each kind independently.
pub const DOUBLE_PLAYER_AND_PERMANENT: &[Scenario] = &[
    Scenario::new("Aetheric Amplifier doubles both energy and poison counters on you")
        .permanents(P0, &[Permanent::new(names::PLAINS); 4])
        .battlefield(P0, &[AMPLIFIER])
        .player_counters(P0, &[energy(3), poison(2)])
        .actions(&[
            ME.activates(AMPLIFIER, 1),
            ME.answers(DecisionKind::Mode, Pick::Number { n: 1 }),
            Resolve,
            ME.player_counters(Energy, 6),
            ME.player_counters(Poison, 4),
        ]),
    Scenario::new("Aetheric Amplifier mode 2 does nothing when you have no counters")
        .permanents(P0, &[Permanent::new(names::PLAINS); 4])
        .battlefield(P0, &[AMPLIFIER])
        .actions(&[
            ME.activates(AMPLIFIER, 1),
            ME.answers(DecisionKind::Mode, Pick::Number { n: 1 }),
            Resolve,
            ME.player_counters(Energy, 0),
            ME.player_counters(Poison, 0),
        ]),
    Scenario::new("Aetheric Amplifier mode 1 doubles counters on target permanent")
        .permanents(
            P0,
            &[
                Permanent::new(names::PLAINS),
                Permanent::new(names::PLAINS),
                Permanent::new(names::PLAINS),
                Permanent::new(names::PLAINS),
                Permanent::new(AMPLIFIER),
                Permanent::new(BEARS).counters(PlusOne, 2),
            ],
        )
        .actions(&[
            ME.activates(AMPLIFIER, 1),
            ME.answers(DecisionKind::Mode, Pick::Number { n: 0 }),
            ME.targets(BEARS),
            Resolve,
            ME.counters(BEARS, PlusOne, 4),
        ]),
];

/// Nissa, Worldsoul Speaker grants an alternative cost of eight {E} for permanent spells only.
pub const NISSA_ENERGY_COST: &[Scenario] =
    &[
        Scenario::new("Nissa lets you pay eight energy instead of mana for a permanent spell")
            .battlefield(P0, &[NISSA])
            .hand(P0, &[GIANT])
            .player_counters(P0, &[energy(9)])
            .actions(&[
                for_energy(ME, GIANT),
                ME.player_counters(Energy, 1),
                Resolve,
                ME.controls(GIANT, 1),
            ]),
    ];

/// Territorial Aetherkite gets {E}{E}, then may pay one or more {E} for a reflexive damage
/// trigger: covers payment after gaining energy, declined payment, and removal in response.
pub const AETHERKITE_REFLEXIVE: &[Scenario] = &[
    Scenario::new(
        "Territorial Aetherkite pays gained energy to deal damage to each other creature",
    )
    .permanents(P0, &[Permanent::new(names::MOUNTAIN); 6])
    .hand(P0, &[AETHERKITE])
    .battlefield(P1, &[BEARS])
    .actions(&[
        ME.casts(AETHERKITE),
        Resolve,
        Resolve,
        ME.answers(DecisionKind::Mode, Pick::Number { n: 2 }),
        ME.player_counters(Energy, 0),
        Resolve,
        THEM.controls(BEARS, 0),
        ME.controls(AETHERKITE, 1),
    ]),
    Scenario::new("Declining to pay energy on Territorial Aetherkite skips the reflexive trigger")
        .permanents(P0, &[Permanent::new(names::MOUNTAIN); 6])
        .hand(P0, &[AETHERKITE])
        .battlefield(P1, &[BEARS])
        .actions(&[
            ME.casts(AETHERKITE),
            Resolve,
            Resolve,
            ME.answers(DecisionKind::Mode, Pick::Number { n: 0 }),
            ME.player_counters(Energy, 2),
            THEM.controls(BEARS, 1),
            ME.controls(AETHERKITE, 1),
        ]),
    Scenario::new("Territorial Aetherkite removed in response still deals reflexive damage")
        .interaction(&[MURDER])
        .permanents(P0, &[Permanent::new(names::MOUNTAIN); 6])
        .hand(P0, &[AETHERKITE])
        .permanents(P1, &[Permanent::new(names::SWAMP); 3])
        .battlefield(P1, &[BEARS])
        .hand(P1, &[MURDER])
        .actions(&[
            ME.casts(AETHERKITE),
            Resolve,
            Resolve,
            ME.answers(DecisionKind::Mode, Pick::Number { n: 2 }),
            ME.player_counters(Energy, 0),
            THEM.casts(MURDER),
            THEM.targets(AETHERKITE),
            Resolve,
            ME.has(Zone::Graveyard, AETHERKITE, 1),
            THEM.controls(BEARS, 0),
        ]),
];

/// Rampaging Aetherhood gets energy equal to its power at upkeep, then pays one or more for
/// +1/+1 counters.
pub const AETHERHOOD_UPKEEP: &[Scenario] = &[Scenario::new(
    "Rampaging Aetherhood gains energy equal to power and pays for +1/+1 counters",
)
.at(1, P1, TurnStep::End)
.battlefield(P0, &[AETHERHOOD])
.actions(&[
    advance_to(2, TurnStep::Upkeep),
    Resolve,
    ME.answers(DecisionKind::Mode, Pick::Number { n: 3 }),
    ME.player_counters(Energy, 1),
    ME.counters(AETHERHOOD, PlusOne, 3),
])];

/// Pia Nalaar, Chief Mechanic pays one or more energy at end step to create an X/X Vehicle token.
pub const PIA_AETHERJET: &[Scenario] =
    &[
        Scenario::new("Pia Nalaar pays energy at end step to create an X/X Nalaar Aetherjet token")
            .at(1, P0, TurnStep::PostcombatMain)
            .battlefield(P0, &[PIA])
            .player_counters(P0, &[energy(3)])
            .actions(&[
                advance_to(1, TurnStep::End),
                Resolve,
                ME.answers(DecisionKind::Mode, Pick::Number { n: 3 }),
                ME.player_counters(Energy, 0),
                ME.controls("Nalaar Aetherjet", 1),
            ]),
    ];

/// Reconfigure paid with {2} or with {E}{E}{E}, and the bonus of the creature that attacks, which
/// counts the energy just gained.
pub const RECONFIGURE_FOR_ENERGY: &[Scenario] = &[
    Scenario::new("Razorfield Ripper counts the energy it has just gained as it attacks")
        .battlefield(P0, &[RIPPER])
        .player_counters(P0, &[energy(2)])
        .actions(&[
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(RIPPER),
            Resolve,
            ME.player_counters(Energy, 3),
            ME.pt(RIPPER, 6, 6),
        ]),
    Scenario::new("Razorfield Ripper reconfigures for three energy and its creature attacks")
        .battlefield(P0, &[RIPPER, BEARS])
        .player_counters(P0, &[energy(3)])
        .actions(&[
            ME.activates(RIPPER, 1),
            Resolve,
            ME.player_counters(Energy, 0),
            ME.creature(RIPPER, false),
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(BEARS),
            Resolve,
            ME.player_counters(Energy, 1),
            ME.pt(BEARS, 3, 3),
        ]),
    Scenario::new("Razorfield Ripper attaches for mana and unattaches for energy")
        .battlefield(P0, &[RIPPER, BEARS, names::PLAINS, names::PLAINS])
        .player_counters(P0, &[energy(3)])
        .actions(&[
            ME.activates(RIPPER, 1),
            ME.chooses_number(0),
            Resolve,
            ME.player_counters(Energy, 3),
            ME.creature(RIPPER, false),
            ME.activates(RIPPER, 2),
            Resolve,
            ME.player_counters(Energy, 0),
            ME.creature(RIPPER, true),
        ]),
    Scenario::new("Two energy does not pay Razorfield Ripper's reconfigure but {2} does")
        .battlefield(P0, &[RIPPER, BEARS, names::PLAINS, names::PLAINS])
        .player_counters(P0, &[energy(2)])
        .actions(&[
            ME.activates(RIPPER, 1),
            Resolve,
            ME.player_counters(Energy, 2),
            ME.creature(RIPPER, false),
            ME.can_activate(RIPPER, false),
        ]),
];

/// Unearth paid with eight energy, and the exile it brings with it.
pub const UNEARTH_FOR_ENERGY: &[Scenario] = &[
    Scenario::new("Salvation Colossus is unearthed for eight energy and exiled at the end step")
        .graveyard(P0, &[COLOSSUS])
        .battlefield(P0, &[BEARS])
        .player_counters(P0, &[energy(9)])
        .actions(&[
            ME.activates(COLOSSUS, 1),
            Resolve,
            ME.player_counters(Energy, 1),
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(COLOSSUS),
            ME.done_attacking(),
            Resolve,
            ME.pt(BEARS, 4, 4),
            ME.pt(COLOSSUS, 9, 9),
            advance_to(1, TurnStep::End),
            Resolve,
            ME.has(Zone::Exile, COLOSSUS, 1),
        ]),
    Scenario::new("An unearthed Salvation Colossus that is destroyed is exiled instead")
        .interaction(&[MURDER])
        .graveyard(P0, &[COLOSSUS])
        .battlefield(P0, &[names::SWAMP, names::SWAMP, names::SWAMP])
        .hand(P0, &[MURDER])
        .player_counters(P0, &[energy(8)])
        .actions(&[
            ME.activates(COLOSSUS, 1),
            Resolve,
            ME.casts(MURDER),
            Resolve,
            ME.has(Zone::Exile, COLOSSUS, 1),
            ME.has(Zone::Graveyard, COLOSSUS, 0),
        ]),
    Scenario::new("Seven energy does not unearth Salvation Colossus")
        .graveyard(P0, &[COLOSSUS])
        .player_counters(P0, &[energy(7)])
        .hand(P0, &[names::PLAINS])
        .actions(&[ME.can_activate(COLOSSUS, false)]),
];

/// Aetherflux Conduit gives energy equal to mana spent to cast a spell (0 for a free spell).
pub const CONDUIT_MANA_SPENT: &[Scenario] = &[Scenario::new(
    "Aetherflux Conduit gives energy equal to mana spent, not for a zero-mana spell",
)
.permanents(P0, &[Permanent::new(names::MOUNTAIN); 4])
.battlefield(P0, &[CONDUIT])
.hand(P0, &[GIANT, names::ORNITHOPTER])
.actions(&[
    ME.casts(GIANT),
    Resolve,
    ME.player_counters(Energy, 4),
    Resolve,
    ME.casts(names::ORNITHOPTER),
    Resolve,
    ME.player_counters(Energy, 4),
    Resolve,
])];

/// This module's scenarios by the card that has the effect, which the oracles play as
/// that card's ([`crate::library::by_card`]).
pub(crate) static BY_CARD: &[(&str, &[Scenario])] = &[
    (AMPLIFIER, DOUBLE_PLAYER_AND_PERMANENT),
    (RIPPER, RECONFIGURE_FOR_ENERGY),
    (COLOSSUS, UNEARTH_FOR_ENERGY),
    (NISSA, NISSA_ENERGY_COST),
    (AETHERKITE, AETHERKITE_REFLEXIVE),
    (AETHERHOOD, AETHERHOOD_UPKEEP),
    (PIA, PIA_AETHERJET),
    (CONDUIT, CONDUIT_MANA_SPENT),
];
