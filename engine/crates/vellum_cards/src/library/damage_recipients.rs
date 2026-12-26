//! Effects that depend on who was dealt damage: a trigger for each source and recipient, a
//! doubling for one recipient alone, and instructions about "a creature dealt damage this way".

use vellum_engine::{DecisionKind, TurnStep, Zone};
use vellum_scenario::{P0, P1, P2, Pick, Scenario};
use vellum_scenario_types::{ME, Player, Resolve, THEM, advance_to, stack};

use super::multiplayer::POD;
use crate::{names, props};

const ANGEL: &str = names::FLAMEBLADE_ANGEL;
const BURN: &str = names::BURN_FROM_WITHIN;
const CASTIGATOR: &str = names::GOLDNIGHT_CASTIGATOR;
const BEHEMOTH: &str = names::SPEARBREAKER_BEHEMOTH;
const REM: &str = names::REM_KAROLUS_STALWART_SLAYER;
const RITES: &str = names::VILLAGE_RITES;
const SHOCK: &str = names::SHOCK;
const BOLT: &str = names::LIGHTNING_BOLT;
const TREASON: &str = names::ACT_OF_TREASON;
const COP: &str = names::CIRCLE_OF_PROTECTION_RED;

const BEAR: &str = props::GREEN_CREATURE.card;
const WALKER: &str = props::PLANESWALKER.card;

/// "Whenever a source an opponent controls deals damage to you or a permanent you control, you
/// may have this creature deal 1 damage to that source's controller". That is
/// whoever controls the source, whose turn it is and who owns the source aside.
pub const EACH_SOURCE_AND_RECIPIENT: &[Scenario] = &[
    Scenario::new("Flameblade Angel answers damage to me and I may decline")
        .interaction(&[SHOCK])
        .battlefield(P0, &[ANGEL])
        .battlefield(P1, &[names::MOUNTAIN, names::MOUNTAIN])
        .hand(P1, &[SHOCK, SHOCK])
        .actions(&[
            THEM.casts(SHOCK),
            THEM.targets_player(ME),
            Resolve,
            Resolve,
            ME.yes(),
            ME.life(18),
            THEM.life(19),
            THEM.casts(SHOCK),
            THEM.targets_player(ME),
            Resolve,
            Resolve,
            ME.no(),
            ME.life(16),
            THEM.life(19),
        ]),
    Scenario::new("Flameblade Angel answers damage to a creature I control")
        .interaction(&[SHOCK])
        .battlefield(P0, &[ANGEL, BEAR])
        .battlefield(P1, &[names::MOUNTAIN])
        .hand(P1, &[SHOCK])
        .actions(&[
            THEM.casts(SHOCK),
            THEM.targets(BEAR),
            Resolve,
            Resolve,
            ME.yes(),
            ME.has(Zone::Graveyard, BEAR, 1),
            THEM.life(19),
        ]),
    Scenario::new("Flameblade Angel ignores damage from my own source")
        .interaction(&[SHOCK])
        .battlefield(P0, &[ANGEL, BEAR, names::MOUNTAIN])
        .hand(P0, &[SHOCK])
        .actions(&[
            ME.casts(SHOCK),
            ME.targets(BEAR),
            Resolve,
            ME.has(Zone::Graveyard, BEAR, 1),
            stack(0),
        ]),
    Scenario::new("Flameblade Angel ignores damage that was all prevented")
        .at(2, P1, TurnStep::PrecombatMain)
        .interaction(&[SHOCK, COP])
        .battlefield(P0, &[ANGEL, COP, names::PLAINS])
        .battlefield(P1, &[names::MOUNTAIN])
        .hand(P1, &[SHOCK])
        .actions(&[
            THEM.casts(SHOCK),
            THEM.targets_player(ME),
            ME.activates(COP, 0),
            // Flameblade Angel is a red source too.
            ME.picks(SHOCK),
            Resolve,
            ME.life(20),
            stack(0),
        ]),
    Scenario::new("Flameblade Angel damages the thief of my creature and not its owner")
        .interaction(&[TREASON])
        .at(2, P1, TurnStep::PrecombatMain)
        .battlefield(P0, &[ANGEL, BEAR])
        .battlefield(P1, &[names::MOUNTAIN; 3])
        .hand(P1, &[TREASON])
        .actions(&[
            THEM.casts(TREASON),
            THEM.targets(BEAR),
            Resolve,
            advance_to(2, TurnStep::BeginningOfCombat),
            THEM.passes(),
            THEM.attacks_with(BEAR),
            ME.answers(DecisionKind::Blocker, Pick::Done),
            advance_to(2, TurnStep::CombatDamage),
            Resolve,
            ME.yes(),
            ME.life(18),
            THEM.life(19),
        ]),
];

/// The source's controller is a second opponent, on the turn of the first.
pub const NOT_THE_ACTIVE_OPPONENT: &[Scenario] = &[POD
    .titled("Flameblade Angel damages the opponent whose spell it was on another's turn")
    .interaction(&[
        SHOCK,
        names::ADELINE_RESPLENDENT_CATHAR,
        names::URZA_LORD_HIGH_ARTIFICER,
        names::REKI_THE_HISTORY_OF_KAMIGAWA,
    ])
    .at(2, P1, TurnStep::PrecombatMain)
    .battlefield(P0, &[ANGEL])
    .battlefield(P2, &[names::MOUNTAIN])
    .hand(P2, &[SHOCK])
    .actions(&[
        Player(P2).casts(SHOCK),
        Player(P2).targets_player(Player(P0)),
        Resolve,
        Resolve,
        Player(P0).yes(),
        Player(P0).life(38),
        Player(P1).life(40),
        Player(P2).life(39),
    ])];

/// "If a source would deal damage to you, it deals double that damage to you instead", and the
/// same of the creature itself: two of them double the damage to their controller twice, and the
/// damage to either of them once.
pub const DOUBLED_FOR_ONE_RECIPIENT: &[Scenario] = &[
    Scenario::new("two Goldnight Castigators quadruple damage to me and double their own")
        .at(2, P1, TurnStep::PrecombatMain)
        .interaction(&[SHOCK, BOLT])
        .battlefield(P0, &[CASTIGATOR, CASTIGATOR])
        .battlefield(P1, &[names::MOUNTAIN; 2])
        .hand(P1, &[SHOCK, BOLT])
        .actions(&[
            THEM.casts(SHOCK),
            THEM.targets_player(ME),
            Resolve,
            ME.life(12),
            THEM.casts(BOLT),
            THEM.targets(CASTIGATOR),
            Resolve,
            // 6 damage, where quadrupled damage would be 12 and destroy the 4/9.
            ME.controls(CASTIGATOR, 2),
        ]),
    Scenario::new("Goldnight Castigator dies to two Lightning Bolts")
        .at(2, P1, TurnStep::PrecombatMain)
        .interaction(&[BOLT])
        .battlefield(P0, &[CASTIGATOR])
        .battlefield(P1, &[names::MOUNTAIN; 2])
        .hand(P1, &[BOLT, BOLT])
        .actions(&[
            THEM.casts(BOLT),
            THEM.targets(CASTIGATOR),
            Resolve,
            ME.controls(CASTIGATOR, 1),
            THEM.casts(BOLT),
            THEM.targets(CASTIGATOR),
            Resolve,
            ME.has(Zone::Graveyard, CASTIGATOR, 1),
        ]),
    Scenario::new("Goldnight Castigator leaves damage to others alone")
        .at(2, P1, TurnStep::PrecombatMain)
        .interaction(&[SHOCK, names::RUMBLING_BALOTH])
        .battlefield(P0, &[CASTIGATOR, names::RUMBLING_BALOTH])
        .battlefield(P1, &[names::MOUNTAIN; 2])
        .hand(P1, &[SHOCK, SHOCK])
        .actions(&[
            THEM.casts(SHOCK),
            THEM.targets(names::RUMBLING_BALOTH),
            Resolve,
            ME.controls(names::RUMBLING_BALOTH, 1),
            THEM.casts(SHOCK),
            THEM.targets_player(THEM),
            Resolve,
            THEM.life(18),
        ]),
];

/// "If a creature is dealt damage this way, it loses indestructible until end of turn. If that
/// creature would die this turn, exile it instead."
pub const CREATURE_DEALT_DAMAGE: &[Scenario] = &[
    Scenario::new("Burn from Within exiles an indestructible creature")
        .interaction(&[BEHEMOTH])
        .battlefield(P0, &[names::MOUNTAIN; 6])
        .hand(P0, &[BURN])
        .battlefield(P1, &[BEHEMOTH])
        .actions(&[
            ME.casts(BURN),
            ME.x(5),
            ME.targets(BEHEMOTH),
            Resolve,
            THEM.has(Zone::Exile, BEHEMOTH, 1),
        ]),
    Scenario::new("Burn from Within lets damage already marked destroy the creature")
        .interaction(&[BEHEMOTH, BOLT])
        .battlefield(P0, &[names::MOUNTAIN; 4])
        .hand(P0, &[BOLT, BOLT, BURN])
        .battlefield(P1, &[BEHEMOTH])
        .actions(&[
            ME.casts(BOLT),
            ME.targets(BEHEMOTH),
            Resolve,
            ME.casts(BOLT),
            ME.targets(BEHEMOTH),
            Resolve,
            THEM.controls(BEHEMOTH, 1),
            ME.casts(BURN),
            ME.x(1),
            ME.targets(BEHEMOTH),
            Resolve,
            THEM.has(Zone::Exile, BEHEMOTH, 1),
        ]),
    Scenario::new("Burn from Within with X of 0 leaves a creature indestructible")
        .interaction(&[BEHEMOTH, BOLT])
        .battlefield(P0, &[names::MOUNTAIN; 3])
        .hand(P0, &[BOLT, BOLT, BURN])
        .battlefield(P1, &[BEHEMOTH])
        .actions(&[
            ME.casts(BOLT),
            ME.targets(BEHEMOTH),
            Resolve,
            ME.casts(BOLT),
            ME.targets(BEHEMOTH),
            Resolve,
            ME.casts(BURN),
            // The last Mountain pays {R}, so X can only be 0.
            ME.targets(BEHEMOTH),
            Resolve,
            THEM.controls(BEHEMOTH, 1),
        ]),
    Scenario::new("a creature damaged by Burn from Within is exiled when it is sacrificed")
        .interaction(&[RITES, BEHEMOTH])
        .battlefield(P0, &[names::MOUNTAIN; 2])
        .hand(P0, &[BURN])
        .battlefield(P1, &[BEHEMOTH, names::SWAMP])
        .library(P1, &[names::ISLAND; 3])
        .hand(P1, &[RITES])
        .actions(&[
            ME.casts(BURN),
            ME.x(1),
            ME.targets(BEHEMOTH),
            Resolve,
            THEM.controls(BEHEMOTH, 1),
            ME.passes(),
            THEM.casts(RITES),
            THEM.has(Zone::Exile, BEHEMOTH, 1),
        ]),
    Scenario::new("a creature whose damage was prevented still goes to the graveyard")
        .interaction(&[RITES, REM])
        .battlefield(P0, &[names::MOUNTAIN; 3])
        .hand(P0, &[BURN])
        .battlefield(P1, &[REM, BEAR, names::SWAMP])
        .library(P1, &[names::ISLAND; 3])
        .hand(P1, &[RITES])
        .actions(&[
            ME.casts(BURN),
            ME.x(2),
            ME.targets(BEAR),
            Resolve,
            THEM.controls(BEAR, 1),
            ME.passes(),
            THEM.casts(RITES),
            THEM.picks(BEAR),
            THEM.has(Zone::Graveyard, BEAR, 1),
        ]),
    Scenario::new("a planeswalker that Burn from Within kills is not exiled")
        .battlefield(P0, &[names::MOUNTAIN; 4])
        .hand(P0, &[BURN])
        .battlefield(P1, &[WALKER])
        .actions(&[
            ME.casts(BURN),
            ME.x(3),
            ME.targets(WALKER),
            Resolve,
            THEM.has(Zone::Graveyard, WALKER, 1),
        ]),
];

pub(crate) static BY_CARD: &[(&str, &[Scenario])] = &[
    (ANGEL, EACH_SOURCE_AND_RECIPIENT),
    (ANGEL, NOT_THE_ACTIVE_OPPONENT),
    (CASTIGATOR, DOUBLED_FOR_ONE_RECIPIENT),
    (BURN, CREATURE_DEALT_DAMAGE),
];
