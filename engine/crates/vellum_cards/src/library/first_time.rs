//! "For the first time each turn" (`Ability::first_time_each_turn`): valiant's "Whenever this
//! creature becomes the target of a spell or ability you control for the first time each
//! turn", "Whenever you gain life for the first time each turn", and "Whenever you surveil for
//! the first time each turn". No rule defines the
//! phrase. Attended Healer's ruling says what it means for life gain: "An ability that
//! triggers whenever you gain life 'for the first time each turn' won't trigger if you gain
//! life during a turn before the permanent with that ability is on the battlefield, even if
//! you gain life again later in the turn."

use vellum_engine::state::CounterKind;
use vellum_engine::{DecisionKind, TurnStep};
use vellum_scenario::{P0, P1, Pick, Scenario};

use vellum_scenario_types::{ME, Resolve, THEM, advance_to, stack};

use crate::{names, props};

pub const MENTOR: &str = names::SEEDGLAIVE_MENTOR;
pub const HEALER: &str = names::ATTENDED_HEALER;
const SNITCH: &str = names::WHISPERING_SNITCH;

const CONSIDER: &str = names::CONSIDER;
const GROWTH: &str = names::GIANT_GROWTH;
const SCIMITAR: &str = props::EQUIPMENT.card;
const REDIRECT: &str = names::REDIRECT;
const FORK: &str = names::FORK;
const NIGHTHAWK: &str = names::VAMPIRE_NIGHTHAWK;
const SWORDS: &str = names::SWORDS_TO_PLOWSHARES;
const MOTHER: &str = names::MOTHER_OF_RUNES;
const INSTINCT: &str = names::TRAITOROUS_INSTINCT;
const INSTINCT_LANDS: &[&str] = &[
    names::MOUNTAIN,
    names::MOUNTAIN,
    names::MOUNTAIN,
    names::MOUNTAIN,
    names::FOREST,
];
const CONTROL: &str = names::CONTROL_MAGIC;
const NATURALIZE: &str = names::NATURALIZE;
const CAT: &str = "Cat Token";

/// Valiant triggers on the first spell or ability of its controller's that targets its
/// creature each turn, and on no later one that turn. Giant Growth twice gives one counter,
/// and the equip ability of Leonin Scimitar, an ability rather than a spell, is a first time
/// too. Its rulings: a spell of yours whose target changes to it, or a copy that targets it,
/// is a first time, and the valiant ability resolves before the spell.
pub const VALIANT: &[Scenario] = &[
    Scenario::new("Giant Growth twice on Seedglaive Mentor in one turn gives one counter")
        .interaction(&[GROWTH])
        .battlefield(P0, &[MENTOR, names::FOREST, names::FOREST])
        .hand(P0, &[GROWTH, GROWTH])
        .actions(&[
            ME.casts(GROWTH),
            Resolve,
            ME.counters(MENTOR, CounterKind::PlusOne, 1),
            Resolve,
            ME.pt(MENTOR, 7, 6),
            ME.casts(GROWTH),
            Resolve,
            ME.counters(MENTOR, CounterKind::PlusOne, 1),
            ME.pt(MENTOR, 10, 9),
        ]),
    Scenario::new("Equipping Seedglaive Mentor is the first time it becomes a target")
        .battlefield(P0, &[MENTOR, SCIMITAR, names::PLAINS])
        .actions(&[
            ME.activates(SCIMITAR, 1),
            Resolve,
            ME.counters(MENTOR, CounterKind::PlusOne, 1),
            Resolve,
            ME.pt(MENTOR, 5, 4),
        ]),
    Scenario::new("Redirect moves your Giant Growth onto Seedglaive Mentor, a first time")
        .interaction(&[GROWTH, REDIRECT])
        .battlefield(
            P0,
            &[
                MENTOR,
                props::VANILLA.card,
                names::FOREST,
                names::ISLAND,
                names::ISLAND,
            ],
        )
        .hand(P0, &[GROWTH, REDIRECT])
        .actions(&[
            ME.casts(GROWTH),
            ME.targets(props::VANILLA.card),
            ME.casts(REDIRECT),
            Resolve,
            ME.targets(MENTOR),
            Resolve,
            ME.counters(MENTOR, CounterKind::PlusOne, 1),
            Resolve,
            ME.pt(MENTOR, 7, 6),
        ]),
    Scenario::new("Fork's copy of Giant Growth targeting Seedglaive Mentor is a first time")
        .interaction(&[GROWTH, FORK])
        .battlefield(
            P0,
            &[
                MENTOR,
                props::VANILLA.card,
                names::FOREST,
                names::MOUNTAIN,
                names::MOUNTAIN,
            ],
        )
        .hand(P0, &[GROWTH, FORK])
        .actions(&[
            ME.casts(GROWTH),
            ME.targets(props::VANILLA.card),
            ME.casts(FORK),
            Resolve,
            ME.targets(MENTOR),
            Resolve,
            ME.counters(MENTOR, CounterKind::PlusOne, 1),
            Resolve,
            ME.pt(MENTOR, 7, 6),
        ]),
    // "If that creature hasn't yet been the target of a spell or ability you control this
    // turn": the spell that took control of it was yours, though it was not your creature yet.
    Scenario::new("Traitorous Instinct already made Seedglaive Mentor its new controller's target")
        .interaction(&[GROWTH, INSTINCT])
        .battlefield(P0, INSTINCT_LANDS)
        .hand(P0, &[INSTINCT, GROWTH])
        .battlefield(P1, &[MENTOR])
        .actions(&[
            ME.casts(INSTINCT),
            Resolve,
            ME.controls(MENTOR, 1),
            ME.casts(GROWTH),
            Resolve,
            ME.counters(MENTOR, CounterKind::PlusOne, 0),
            ME.pt(MENTOR, 8, 5),
        ]),
    // The first spell of the player who has it now is a first time, though the player who had
    // it earlier in the turn targeted it too.
    Scenario::new("Seedglaive Mentor triggers for each player who controls it in one turn")
        .interaction(&[GROWTH, CONTROL, NATURALIZE])
        .at(1, P0, TurnStep::PostcombatMain)
        .battlefield(
            P0,
            &[
                names::ISLAND,
                names::ISLAND,
                names::ISLAND,
                names::ISLAND,
                names::FOREST,
            ],
        )
        .hand(P0, &[CONTROL, GROWTH])
        .library(P1, &[names::PLAINS; 3])
        .battlefield(P1, &[MENTOR, names::FOREST, names::FOREST, names::FOREST])
        .hand(P1, &[NATURALIZE, GROWTH])
        .actions(&[
            ME.casts(CONTROL),
            Resolve,
            ME.controls(MENTOR, 1),
            advance_to(2, TurnStep::PrecombatMain),
            THEM.passes(),
            ME.casts(GROWTH),
            Resolve,
            ME.counters(MENTOR, CounterKind::PlusOne, 1),
            Resolve,
            THEM.casts(NATURALIZE),
            Resolve,
            THEM.controls(MENTOR, 1),
            THEM.casts(GROWTH),
            Resolve,
            THEM.counters(MENTOR, CounterKind::PlusOne, 2),
        ]),
];

/// Vampire Nighthawk's combat damage gains its controller life, the first time that turn, and
/// Swords to Plowshares on it then gains them life again, which is not: Attended Healer makes
/// one Cat. The lifelink Attended Healer gives another Cleric lasts until end of turn, so the
/// Cleric blocking in the opponent's turn gains no life.
pub const LIFE: &[Scenario] = &[
    Scenario::new("Lifelink damage and then Swords to Plowshares make Attended Healer one Cat")
        .interaction(&[NIGHTHAWK, SWORDS])
        .battlefield(P0, &[HEALER, NIGHTHAWK, names::PLAINS])
        .hand(P0, &[SWORDS])
        .actions(&[
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(NIGHTHAWK),
            ME.done_attacking(),
            advance_to(1, TurnStep::PostcombatMain),
            ME.life(22),
            THEM.life(18),
            ME.controls(CAT, 1),
            ME.casts(SWORDS),
            ME.targets(NIGHTHAWK),
            Resolve,
            ME.life(24),
            ME.controls(CAT, 1),
        ]),
    Scenario::new("Life gained before Attended Healer enters was the first time that turn")
        .interaction(&[SWORDS])
        .battlefield(
            P0,
            &[
                props::VANILLA.card,
                props::GREEN_CREATURE.card,
                names::PLAINS,
                names::PLAINS,
                names::PLAINS,
                names::PLAINS,
                names::PLAINS,
                names::PLAINS,
            ],
        )
        .hand(P0, &[SWORDS, HEALER, SWORDS])
        .actions(&[
            ME.casts(SWORDS),
            ME.targets(props::VANILLA.card),
            Resolve,
            ME.casts(HEALER),
            Resolve,
            ME.casts(SWORDS),
            ME.targets(props::GREEN_CREATURE.card),
            Resolve,
            ME.controls(CAT, 0),
        ]),
    Scenario::new("The lifelink Attended Healer gives ends with the turn")
        .interaction(&[MOTHER])
        .battlefield(
            P0,
            &[HEALER, MOTHER, names::PLAINS, names::PLAINS, names::PLAINS],
        )
        .battlefield(P1, &[props::VANILLA.card])
        .library(P0, &[names::PLAINS; 3])
        .library(P1, &[names::PLAINS; 3])
        .actions(&[
            ME.activates(HEALER, 1),
            Resolve,
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.done_attacking(),
            advance_to(2, TurnStep::BeginningOfCombat),
            THEM.passes(),
            // Mother of Runes's ability gives its controller priority too.
            ME.passes(),
            THEM.attacks_with(props::VANILLA.card),
            ME.passes(),
            ME.chooses(DecisionKind::Blocker, MOTHER),
            ME.answers(DecisionKind::Blocker, Pick::Done),
            advance_to(2, TurnStep::EndOfCombat),
            ME.life(20),
            ME.controls(CAT, 0),
        ]),
];

/// "Whenever you surveil for the first time each turn, this creature deals 1 damage to each
/// opponent and you gain 1 life." The first surveil is the player's first of the turn, whether or not the ability's
/// permanent was there to see it, and an opponent's surveil is not one.
const SURVEIL: &[Scenario] = &[
    Scenario::new("Whispering Snitch triggers for the first of two surveils in a turn")
        .interaction(&[CONSIDER])
        .battlefield(P0, &[SNITCH, names::ISLAND, names::ISLAND])
        .hand(P0, &[CONSIDER, CONSIDER])
        .library(P0, &[names::PLAINS; 4])
        .actions(&[
            ME.casts(CONSIDER),
            Resolve,
            ME.done_picking(),
            stack(1),
            Resolve,
            THEM.life(19),
            ME.life(21),
            ME.casts(CONSIDER),
            Resolve,
            ME.done_picking(),
            stack(0),
            THEM.life(19),
        ]),
    Scenario::new("Whispering Snitch misses a first surveil before it entered")
        .interaction(&[CONSIDER])
        .battlefield(
            P0,
            &[names::ISLAND, names::ISLAND, names::SWAMP, names::SWAMP],
        )
        .hand(P0, &[CONSIDER, SNITCH, CONSIDER])
        .library(P0, &[names::PLAINS; 4])
        .actions(&[
            ME.casts(CONSIDER),
            Resolve,
            ME.done_picking(),
            ME.casts(SNITCH),
            Resolve,
            ME.casts(CONSIDER),
            Resolve,
            ME.done_picking(),
            stack(0),
            THEM.life(20),
        ]),
    Scenario::new("Whispering Snitch does not trigger as an opponent surveils")
        .interaction(&[CONSIDER])
        .at(2, P1, TurnStep::PrecombatMain)
        .battlefield(P0, &[SNITCH])
        .battlefield(P1, &[names::ISLAND])
        .hand(P1, &[CONSIDER])
        .library(P1, &[names::PLAINS; 3])
        .actions(&[
            THEM.casts(CONSIDER),
            Resolve,
            THEM.done_picking(),
            stack(0),
            THEM.life(20),
            ME.life(20),
        ]),
];

/// This module's scenarios by the card that has the effect, which the oracles play as
/// that card's ([`crate::library::by_card`]).
pub(crate) static BY_CARD: &[(&str, &[Scenario])] =
    &[(MENTOR, VALIANT), (HEALER, LIFE), (SNITCH, SURVEIL)];
