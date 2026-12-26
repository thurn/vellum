//! Counters whose keyword is more than a bit (decayed), an ability with exactly X targets,
//! several kinds of counter on one arrival, "when damage is prevented this way", "for each
//! color" and an Equipment that prevents some of each source's damage.

use vellum_engine::{DecisionKind, TurnStep, Zone, state::CounterKind};
use vellum_scenario::{P0, P1, Scenario};
use vellum_scenario_types::{ME, Pick, Resolve, THEM, advance_to, stack, wins};

use crate::{names, props};

const RAKSHASA: &str = names::ROT_CURSE_RAKSHASA;
const PERENNATION: &str = names::PERENNATION;
const FORWARD: &str = names::NEW_WAY_FORWARD;
const CALL: &str = names::CALL_THE_SPIRIT_DRAGONS;
const BOLT: &str = names::LIGHTNING_BOLT;
const SHIELD: &str = names::SHIELD_OF_THE_REALM;
const SHOCK: &str = names::SHOCK;
const HAMMER: &str = names::VOLCANIC_HAMMER;
const GIANT: &str = names::HILL_GIANT;
const BEAR: &str = props::GREEN_CREATURE.card;
const FLIER: &str = props::FLIER.card;
const VANILLA: &str = props::VANILLA.card;

const FORWARD_LANDS: [&str; 5] = [
    names::ISLAND,
    names::ISLAND,
    names::ISLAND,
    names::MOUNTAIN,
    names::PLAINS,
];

const PERENNATION_LANDS: [&str; 6] = [
    names::PLAINS,
    names::SWAMP,
    names::FOREST,
    names::FOREST,
    names::FOREST,
    names::FOREST,
];

const WALKER: &str = props::PLANESWALKER.card;
/// The printed loyalty of [`WALKER`].
const WALKER_LOYALTY: u8 = 3;
const UNPREVENTABLE: &str = names::FRENZIED_BALOTH;

const WHITE: &str = names::PEARL_DRAGON;
const BLUE: &str = names::KEIGA_THE_TIDE_STAR;
const BLACK: &str = names::EBON_DRAGON;
const RED: &str = names::SHIVAN_DRAGON;
const GREEN: &str = names::JUGAN_THE_RISING_STAR;
const GREEN_WHITE: &str = names::DROMOKA_THE_ETERNAL;

/// A decayed counter gives its creature the whole keyword (see CR 122.1b and CR 702.147a), and
/// "each of X target creatures" of an activated ability takes the X of its cost, which is never
/// more than the legal targets.
pub const DECAYED: &[Scenario] = &[
    Scenario::new(
        "Creatures with decayed counters can't block, and are sacrificed after attacking",
    )
    .graveyard(P0, &[RAKSHASA])
    .battlefield(
        P0,
        &[BEAR, names::SWAMP, names::SWAMP, names::SWAMP, names::SWAMP],
    )
    .battlefield(P1, &[FLIER, VANILLA])
    .actions(&[
        ME.activates(RAKSHASA, 2),
        // Four lands pay for an X of 0, 1 or 2.
        ME.deciding(DecisionKind::X, 3),
        ME.x(2),
        ME.targets(BEAR),
        ME.targets(FLIER),
        ME.has(Zone::Exile, RAKSHASA, 1),
        Resolve,
        ME.counters(BEAR, CounterKind::Decayed, 1),
        THEM.counters(FLIER, CounterKind::Decayed, 1),
        advance_to(1, TurnStep::BeginningOfCombat),
        ME.passes(),
        ME.attacks_with(BEAR),
        stack(1),
        Resolve,
        ME.passes(),
        // Only the creature with no counter may block.
        THEM.deciding(DecisionKind::Blocker, 2),
        THEM.answers(DecisionKind::Blocker, Pick::Done),
        advance_to(1, TurnStep::EndOfCombat),
        THEM.life(18),
        stack(1),
        Resolve,
        ME.has(Zone::Graveyard, BEAR, 1),
        THEM.controls(FLIER, 1),
    ]),
    Scenario::new("X is no more than the number of creatures to target")
        .graveyard(P0, &[RAKSHASA])
        .battlefield(P0, &[names::SWAMP; 6])
        .battlefield(P1, &[BEAR])
        .actions(&[
            ME.activates(RAKSHASA, 2),
            ME.deciding(DecisionKind::X, 2),
            ME.x(1),
            Resolve,
            THEM.counters(BEAR, CounterKind::Decayed, 1),
        ]),
];

/// "With a hexproof counter and an indestructible counter on it": both are there as the
/// permanent enters (see CR 122.6a), and each gives its keyword.
pub const TWO_KINDS_ON_ARRIVAL: &[Scenario] = &[
    Scenario::new("A planeswalker returns with its loyalty and both of the counters it is given")
        .graveyard(P0, &[WALKER])
        .hand(P0, &[PERENNATION])
        .battlefield(P0, &PERENNATION_LANDS)
        .actions(&[
            ME.casts(PERENNATION),
            Resolve,
            ME.has_loyalty(WALKER, WALKER_LOYALTY),
            ME.counters(WALKER, CounterKind::Hexproof, 1),
            ME.counters(WALKER, CounterKind::Indestructible, 1),
        ]),
    Scenario::new("A creature returns with a hexproof counter and an indestructible counter")
        .interaction(&[BOLT])
        .graveyard(P0, &[BEAR])
        .hand(P0, &[PERENNATION])
        .hand(P1, &[BOLT])
        .battlefield(P0, &PERENNATION_LANDS)
        .battlefield(P1, &[names::MOUNTAIN])
        .actions(&[
            ME.casts(PERENNATION),
            Resolve,
            ME.counters(BEAR, CounterKind::Hexproof, 1),
            ME.counters(BEAR, CounterKind::Indestructible, 1),
            advance_to(2, TurnStep::PrecombatMain),
            // The Bolt can target the two players and not the creature.
            THEM.casts(BOLT),
            THEM.deciding(DecisionKind::Target, 2),
            THEM.targets_player(ME),
            Resolve,
            ME.life(17),
        ]),
];

/// "When damage is prevented this way" (see CR 615.5 and CR 603.12) carries the amount and the
/// controller of the source.
pub const PREVENTED_THIS_WAY: &[Scenario] = &[
    Scenario::new("Damage a shield prevents is dealt to its source's controller and drawn")
        .interaction(&[BOLT])
        .at(2, P1, TurnStep::PrecombatMain)
        .hand(P0, &[FORWARD])
        .hand(P1, &[BOLT])
        .library(P0, &[names::ISLAND; 5])
        .battlefield(P0, &FORWARD_LANDS)
        .battlefield(P1, &[names::MOUNTAIN])
        .actions(&[
            THEM.casts(BOLT),
            THEM.targets_player(ME),
            ME.casts(FORWARD),
            Resolve,
            ME.picks(BOLT),
            // The Bolt, and then the ability.
            Resolve,
            Resolve,
            ME.life(20),
            THEM.life(17),
            ME.has_cards(Zone::Hand, 3),
        ]),
    Scenario::new("The shield prevents one source's combat damage, once")
        .at(2, P1, TurnStep::PrecombatMain)
        .hand(P0, &[FORWARD])
        .library(P0, &[names::ISLAND; 5])
        .battlefield(P0, &FORWARD_LANDS)
        .battlefield(P1, &[BEAR, FLIER])
        .actions(&[
            advance_to(2, TurnStep::BeginningOfCombat),
            THEM.passes(),
            ME.casts(FORWARD),
            Resolve,
            ME.picks(BEAR),
            THEM.attacks_with(BEAR),
            THEM.answers(DecisionKind::Attacker, Pick::Done),
            advance_to(2, TurnStep::CombatDamage),
            ME.life(20),
            stack(1),
            Resolve,
            THEM.life(18),
            ME.has_cards(Zone::Hand, 2),
            stack(0),
        ]),
    Scenario::new("Damage that can't be prevented is dealt, and the shield answers nothing")
        .interaction(&[UNPREVENTABLE])
        .at(2, P1, TurnStep::PrecombatMain)
        .hand(P0, &[FORWARD])
        .library(P0, &[names::ISLAND; 5])
        .battlefield(P0, &FORWARD_LANDS)
        .battlefield(P1, &[UNPREVENTABLE])
        .actions(&[
            advance_to(2, TurnStep::BeginningOfCombat),
            THEM.passes(),
            ME.casts(FORWARD),
            Resolve,
            ME.picks(UNPREVENTABLE),
            THEM.attacks_with(UNPREVENTABLE),
            advance_to(2, TurnStep::EndOfCombat),
            stack(0),
            ME.life(17),
            THEM.life(20),
            ME.has_cards(Zone::Hand, 0),
        ]),
];

/// "For each color, put a +1/+1 counter on a Dragon you control of that color."
pub const FOR_EACH_COLOR: &[Scenario] = &[
    Scenario::new("Counters on five Dragons, one of each color, win the game")
        .interaction(&[WHITE, BLUE, BLACK, RED, GREEN])
        .at(2, P1, TurnStep::End)
        .battlefield(P0, &[CALL, WHITE, BLUE, BLACK, RED, GREEN])
        .actions(&[advance_to(3, TurnStep::Upkeep), stack(1), Resolve, wins(ME)]),
    Scenario::new("A Dragon of two colors can get two counters, and four Dragons don't win")
        .interaction(&[GREEN_WHITE, BLUE, BLACK, RED])
        .at(2, P1, TurnStep::End)
        .battlefield(P0, &[CALL, GREEN_WHITE, BLUE, BLACK, RED, VANILLA])
        .actions(&[
            advance_to(3, TurnStep::Upkeep),
            stack(1),
            Resolve,
            ME.counters(GREEN_WHITE, CounterKind::PlusOne, 2),
            ME.counters(BLUE, CounterKind::PlusOne, 1),
            ME.counters(BLACK, CounterKind::PlusOne, 1),
            ME.counters(RED, CounterKind::PlusOne, 1),
            ME.counters(VANILLA, CounterKind::PlusOne, 0),
        ]),
    Scenario::new("The controller chooses between two Dragons of a color")
        .interaction(&[GREEN_WHITE, WHITE, RED])
        .at(2, P1, TurnStep::End)
        .battlefield(P0, &[CALL, GREEN_WHITE, WHITE])
        .battlefield(P1, &[RED])
        .actions(&[
            advance_to(3, TurnStep::Upkeep),
            Resolve,
            ME.deciding(DecisionKind::ChooseObject, 2),
            ME.picks(WHITE),
            ME.counters(WHITE, CounterKind::PlusOne, 1),
            ME.counters(GREEN_WHITE, CounterKind::PlusOne, 1),
            THEM.counters(RED, CounterKind::PlusOne, 0),
        ]),
];

/// "If a source would deal damage to equipped creature, prevent 2 of that damage"
/// ([`vellum_card::Rewrite::Prevent`]): 2 from each source and each time, whoever controls the
/// source, for the creature that is equipped as the damage would be dealt (see CR 615.1a and
/// CR 615.6).
pub const SOME_OF_EACH_DAMAGE: &[Scenario] = &[
    // Hill Giant has 2 damage marked after combat, 1 from each blocker, so 1 more destroys it.
    Scenario::new("Shield of the Realm prevents 2 of the damage of each of two blockers")
        .interaction(&[GIANT, HAMMER])
        .battlefield(
            P0,
            &[
                SHIELD,
                GIANT,
                names::MOUNTAIN,
                names::MOUNTAIN,
                names::MOUNTAIN,
            ],
        )
        .battlefield(P1, &[props::GREEN_WHITE_CREATURE.card, FLIER])
        .hand(P0, &[HAMMER])
        .actions(&[
            ME.activates(SHIELD, 1),
            Resolve,
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(GIANT),
            THEM.chooses(DecisionKind::Blocker, props::GREEN_WHITE_CREATURE.card),
            THEM.chooses(DecisionKind::Blocker, FLIER),
            ME.chooses(
                DecisionKind::DamageDivision,
                props::GREEN_WHITE_CREATURE.card,
            ),
            advance_to(1, TurnStep::PostcombatMain),
            ME.controls(GIANT, 1),
            ME.casts(HAMMER),
            ME.targets(GIANT),
            Resolve,
            ME.has(Zone::Graveyard, GIANT, 1),
        ]),
    Scenario::new("Shield of the Realm prevents damage each time, and only to its creature now")
        .interaction(&[GIANT, SHOCK, BOLT])
        .battlefield(
            P0,
            &[
                SHIELD,
                BEAR,
                GIANT,
                names::MOUNTAIN,
                names::MOUNTAIN,
                names::MOUNTAIN,
                names::MOUNTAIN,
                names::MOUNTAIN,
                names::MOUNTAIN,
            ],
        )
        .hand(P0, &[SHOCK, SHOCK, SHOCK, BOLT])
        .actions(&[
            ME.activates(SHIELD, 1),
            ME.targets(BEAR),
            Resolve,
            ME.casts(SHOCK),
            ME.targets(BEAR),
            Resolve,
            ME.casts(SHOCK),
            ME.targets(BEAR),
            Resolve,
            ME.controls(BEAR, 1),
            ME.activates(SHIELD, 1),
            ME.targets(GIANT),
            Resolve,
            ME.casts(BOLT),
            ME.targets(GIANT),
            Resolve,
            ME.controls(GIANT, 1),
            ME.casts(SHOCK),
            ME.targets(BEAR),
            Resolve,
            ME.has(Zone::Graveyard, BEAR, 1),
        ]),
    Scenario::new("Shield of the Realm prevents none of the damage that can't be prevented")
        .interaction(&[GIANT, UNPREVENTABLE])
        .battlefield(P0, &[SHIELD, GIANT, UNPREVENTABLE, names::MOUNTAIN])
        .battlefield(P1, &[props::GREEN_WHITE_CREATURE.card])
        .actions(&[
            ME.activates(SHIELD, 1),
            ME.targets(GIANT),
            Resolve,
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(GIANT),
            ME.done_attacking(),
            THEM.chooses(DecisionKind::Blocker, props::GREEN_WHITE_CREATURE.card),
            advance_to(1, TurnStep::PostcombatMain),
            ME.has(Zone::Graveyard, GIANT, 1),
            ME.controls(SHIELD, 1),
        ]),
];

/// This module's scenarios by the card that has the effect, which the oracles play as
/// that card's ([`crate::library::by_card`]).
pub(crate) static BY_CARD: &[(&str, &[Scenario])] = &[
    (RAKSHASA, DECAYED),
    (PERENNATION, TWO_KINDS_ON_ARRIVAL),
    (FORWARD, PREVENTED_THIS_WAY),
    (CALL, FOR_EACH_COLOR),
    (SHIELD, SOME_OF_EACH_DAMAGE),
];
