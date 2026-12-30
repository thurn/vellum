//! What hears a roll of dice, and who chooses the blocks a roll decides: a die that shows its
//! highest face ([CR 706.2]), once for each such die ([CR 603.2c]), a roll of any number of dice
//! heard once, and blocks that another player declares ([CR 509.1]). Berserker's Frenzy,
//! Netherese Puzzle-Ward and Vrondiss, Rage of Ancients.
//!
//! [CR 509.1]: https://yawgatog.com/resources/magic-rules/#R5091
//! [CR 603.2c]: https://yawgatog.com/resources/magic-rules/#R6032c
//! [CR 706.2]: https://yawgatog.com/resources/magic-rules/#R7062

use vellum_card::Zone;
use vellum_engine::{DecisionKind, TurnStep};
use vellum_scenario::{Action, Assertion, P0, P1, P2, Pick, Scenario};
use vellum_scenario_types::{ME, Player, Resolve, THEM, advance_to, stack};

use crate::names;

const ISLAND: &str = names::ISLAND;
const MOUNTAIN: &str = names::MOUNTAIN;
const FOREST: &str = names::FOREST;

const FRENZY: &str = names::BERSERKERS_FRENZY;
const WARD: &str = names::NETHERESE_PUZZLE_WARD;
const VRONDISS: &str = names::VRONDISS_RAGE_OF_ANCIENTS;
const SPIRIT: &str = "Dragon Spirit Token";

/// A 2/2, a 1/1, a 3/3 and a 1/1 whose {T} ability can be activated at any time.
const BEARS: &str = names::GRIZZLY_BEARS;
const MERFOLK: &str = names::MERFOLK_OF_THE_PEARL_TRIDENT;
const COURSER: &str = names::CENTAUR_COURSER;
const MOTHER: &str = names::MOTHER_OF_RUNES;
/// "{5}{U}: Roll a d20."
const ROLLER: &str = names::ARCANE_INVESTIGATOR;
const BOLT: &str = names::LIGHTNING_BOLT;
const ASSAULT: &str = names::RELENTLESS_ASSAULT;
/// "{1}, {T}: Roll X six-sided dice, where X is the number of Bobbleheads you control. Create a tapped
/// Treasure token for each even result."
const BOBBLEHEAD: &str = names::LUCK_BOBBLEHEAD;
const PLAINS: &str = names::PLAINS;

/// Player 0 attacks with a Centaur Courser into two creatures.
const CHARGE: Scenario = Scenario::setup()
    .battlefield(P0, &[COURSER, MOUNTAIN, MOUNTAIN, MOUNTAIN])
    .battlefield(P1, &[BEARS, MERFOLK])
    .hand(P0, &[FRENZY]);

const fn can_cast(available: bool) -> Action {
    Action::assert(Assertion::CastAvailable {
        player: P0,
        zone: Zone::Hand,
        card: FRENZY,
        available,
    })
}

const FRENZIES: &[Scenario] = &[
    CHARGE
        .titled(
            "Berserker's Frenzy keeps the higher roll, and at 14 the chosen creature must block",
        )
        // Only the caster rolls: another player's dice would come up 20.
        .rolls(&[3, 14, 20, 20])
        .actions(&[
            ME.casts(FRENZY),
            Resolve,
            ME.picks_up_to(MERFOLK),
            ME.done_picking(),
            ME.attacks_with(COURSER),
            // The Merfolk has to block, and the Bears may.
            THEM.chooses(DecisionKind::Blocker, MERFOLK),
            THEM.answers(DecisionKind::Blocker, Pick::Done),
            advance_to(1, TurnStep::PostcombatMain),
            THEM.life(20),
            THEM.controls(MERFOLK, 0),
            THEM.controls(BEARS, 1),
        ]),
    CHARGE
        .titled("Berserker's Frenzy may choose no creature, and then nothing has to block")
        .rolls(&[14, 14])
        .actions(&[
            ME.casts(FRENZY),
            Resolve,
            ME.done_picking(),
            ME.attacks_with(COURSER),
            THEM.answers(DecisionKind::Blocker, Pick::Done),
            advance_to(1, TurnStep::PostcombatMain),
            THEM.life(17),
        ]),
    CHARGE
        .titled("at 15 Berserker's Frenzy's caster chooses the blocks")
        .rolls(&[15, 2])
        .actions(&[
            ME.casts(FRENZY),
            Resolve,
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(COURSER),
            ME.chooses(DecisionKind::Blocker, BEARS),
            ME.answers(DecisionKind::Blocker, Pick::Done),
            advance_to(1, TurnStep::PostcombatMain),
            THEM.life(20),
            THEM.controls(BEARS, 0),
            THEM.controls(MERFOLK, 1),
        ]),
    CHARGE
        .titled("Berserker's Frenzy's caster may choose that nothing blocks")
        .rolls(&[2, 20])
        .actions(&[
            ME.casts(FRENZY),
            Resolve,
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(COURSER),
            ME.answers(DecisionKind::Blocker, Pick::Done),
            advance_to(1, TurnStep::PostcombatMain),
            THEM.life(17),
        ]),
    CHARGE
        .titled("Berserker's Frenzy's caster chooses the blocks of a second combat too")
        .interaction(&[ASSAULT])
        .rolls(&[15, 2])
        .battlefield(
            P0,
            &[
                COURSER, MOUNTAIN, MOUNTAIN, MOUNTAIN, MOUNTAIN, MOUNTAIN, MOUNTAIN, MOUNTAIN,
            ],
        )
        .hand(P0, &[FRENZY, ASSAULT])
        .actions(&[
            ME.casts(FRENZY),
            Resolve,
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(COURSER),
            ME.answers(DecisionKind::Blocker, Pick::Done),
            advance_to(1, TurnStep::PostcombatMain),
            THEM.life(17),
            ME.casts(ASSAULT),
            Resolve,
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(COURSER),
            ME.chooses(DecisionKind::Blocker, MERFOLK),
            ME.answers(DecisionKind::Blocker, Pick::Done),
            advance_to(1, TurnStep::PostcombatMain),
            THEM.life(17),
            THEM.controls(MERFOLK, 0),
        ]),
    CHARGE
        .titled("Berserker's Frenzy can't be cast once blockers are declared")
        .interaction(&[MOTHER])
        .battlefield(P0, &[COURSER, MOTHER, MOUNTAIN, MOUNTAIN, MOUNTAIN])
        .actions(&[
            can_cast(true),
            advance_to(1, TurnStep::BeginningOfCombat),
            can_cast(true),
            ME.passes(),
            ME.attacks_with(COURSER),
            ME.done_attacking(),
            can_cast(true),
            ME.passes(),
            THEM.chooses(DecisionKind::Blocker, MERFOLK),
            THEM.answers(DecisionKind::Blocker, Pick::Done),
            can_cast(false),
            advance_to(1, TurnStep::PostcombatMain),
            can_cast(false),
        ]),
    CHARGE
        .titled("Berserker's Frenzy's caster chooses the blocks of each defending player")
        .seats(3)
        .rolls(&[15, 2])
        .battlefield(P0, &[COURSER, BEARS, MOUNTAIN, MOUNTAIN, MOUNTAIN])
        .battlefield(P1, &[MERFOLK])
        .battlefield(P2, &[MERFOLK])
        .actions(&[
            ME.casts(FRENZY),
            Resolve,
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(COURSER),
            ME.answers(DecisionKind::AttackTarget, Pick::Player { player: P1 }),
            ME.attacks_with(BEARS),
            ME.answers(DecisionKind::AttackTarget, Pick::Player { player: P2 }),
            ME.chooses(DecisionKind::Blocker, MERFOLK),
            ME.answers(DecisionKind::Blocker, Pick::Done),
            advance_to(1, TurnStep::PostcombatMain),
            Player(P1).life(20),
            Player(P2).life(18),
        ]),
];

const WARDS: &[Scenario] = &[
    Scenario::new("Netherese Puzzle-Ward scries before it draws for its own natural 4")
        .at(1, P0, TurnStep::PrecombatMain)
        .rolls(&[4])
        .battlefield(P0, &[WARD])
        .library(P0, &[FOREST, ISLAND, ISLAND, ISLAND, ISLAND])
        .library(P1, &[ISLAND; 3])
        .actions(&[
            advance_to(3, TurnStep::Upkeep),
            Resolve,
            // Puts the Forest on the bottom, so an Island is the card drawn.
            ME.picks_up_to(FOREST),
            ME.done_picking(),
            ME.has_cards(Zone::Hand, 0),
            stack(1),
            Resolve,
            ME.has(Zone::Hand, ISLAND, 1),
        ]),
    Scenario::new("Netherese Puzzle-Ward hears a natural 20 of another card's d20")
        .interaction(&[ROLLER])
        .rolls(&[20])
        .battlefield(
            P0,
            &[
                WARD, WARD, ROLLER, ISLAND, ISLAND, ISLAND, ISLAND, ISLAND, ISLAND,
            ],
        )
        .library(P0, &[MOUNTAIN, FOREST, ISLAND, ISLAND, ISLAND])
        .actions(&[
            ME.activates(ROLLER, 0),
            Resolve,
            ME.picks(FOREST),
            ME.picks(MOUNTAIN),
            // The card taken, and one drawn for each Netherese Puzzle-Ward.
            ME.has_cards(Zone::Hand, 3),
            ME.has(Zone::Hand, ISLAND, 2),
        ]),
    Scenario::new("Netherese Puzzle-Ward ignores a 19 of a d20")
        .interaction(&[ROLLER])
        .rolls(&[19])
        .battlefield(
            P0,
            &[WARD, ROLLER, ISLAND, ISLAND, ISLAND, ISLAND, ISLAND, ISLAND],
        )
        .library(P0, &[MOUNTAIN, FOREST, ISLAND, ISLAND, ISLAND])
        .actions(&[
            ME.activates(ROLLER, 0),
            Resolve,
            ME.picks(FOREST),
            ME.picks(MOUNTAIN),
            ME.has_cards(Zone::Hand, 1),
        ]),
];

/// Player 0 rolls a d20 with Vrondiss in play.
const ROLLED: Scenario = Scenario::setup()
    .interaction(&[ROLLER])
    .rolls(&[5])
    .battlefield(
        P0,
        &[
            VRONDISS, ROLLER, ISLAND, ISLAND, ISLAND, ISLAND, ISLAND, ISLAND,
        ],
    )
    .library(P0, &[ISLAND; 6]);

const RAGES: &[Scenario] = &[
    ROLLED
        .titled("a roll lets Vrondiss damage itself, which makes a Dragon Spirit")
        .actions(&[
            ME.activates(ROLLER, 0),
            Resolve,
            stack(1),
            Resolve,
            ME.yes(),
            stack(1),
            Resolve,
            ME.yes(),
            ME.controls(SPIRIT, 1),
            ME.token_pt(SPIRIT, 5, 4),
            ME.controls(VRONDISS, 1),
        ]),
    ROLLED
        .titled("a Dragon Spirit is sacrificed once it deals damage")
        .library(P1, &[ISLAND; 6])
        .actions(&[
            ME.activates(ROLLER, 0),
            Resolve,
            Resolve,
            ME.yes(),
            Resolve,
            ME.yes(),
            ME.controls(SPIRIT, 1),
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.done_attacking(),
            advance_to(3, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(SPIRIT),
            ME.done_attacking(),
            advance_to(3, TurnStep::CombatDamage),
            THEM.life(15),
            stack(1),
            Resolve,
            ME.controls(SPIRIT, 0),
            ME.controls(VRONDISS, 1),
        ]),
    ROLLED.titled("Vrondiss need not damage itself").actions(&[
        ME.activates(ROLLER, 0),
        Resolve,
        Resolve,
        ME.no(),
        stack(0),
        ME.controls(SPIRIT, 0),
    ]),
    ROLLED
        .titled("Vrondiss makes a Dragon Spirit for damage that destroys it")
        .interaction(&[BOLT])
        .battlefield(P0, &[VRONDISS, MOUNTAIN, MOUNTAIN])
        .hand(P0, &[BOLT, BOLT])
        .actions(&[
            ME.casts(BOLT),
            ME.targets(VRONDISS),
            Resolve,
            Resolve,
            ME.no(),
            ME.casts(BOLT),
            ME.targets(VRONDISS),
            Resolve,
            ME.has(Zone::Graveyard, VRONDISS, 1),
            Resolve,
            ME.yes(),
            ME.controls(SPIRIT, 1),
        ]),
    ROLLED
        .titled("two dice of one roll trigger Vrondiss once")
        .interaction(&[BOBBLEHEAD])
        .rolls(&[1, 3])
        .battlefield(P0, &[VRONDISS, BOBBLEHEAD, BOBBLEHEAD, PLAINS])
        .actions(&[ME.activates(BOBBLEHEAD, 1), Resolve, stack(1)]),
];

/// This module's scenarios by the card that has the effect, which the oracles play as
/// that card's ([`crate::library::by_card`]).
pub(crate) static BY_CARD: &[(&str, &[Scenario])] =
    &[(FRENZY, FRENZIES), (WARD, WARDS), (VRONDISS, RAGES)];
