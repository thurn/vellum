//! What visits to Attractions leave behind: a creature flying until somebody rolls a 1 (see CR 611.2a),
//! a creature phased out until the player who sent it up rolls low while visiting (see CR 610.4), and a card in
//! exile copied on each visit of one Attraction (see CR 603.7b).

use vellum_card::CounterKind;
use vellum_engine::{DecisionKind, TurnStep, Zone};
use vellum_scenario::{P0, P1, Scenario};
use vellum_scenario_types::{Action, Permanent, Player, Resolve, advance_to, stack};

use crate::names;

const TOWER: &str = names::DROP_TOWER;
const WHEEL: &str = names::FERRIS_WHEEL;
const MYRA: &str = names::MYRA_THE_MAGNIFICENT;
const BOOTH: &str = names::INFORMATION_BOOTH;
/// Rolls to visit its controller's Attractions as it enters.
const CUTTER: &str = names::LINE_CUTTER;
/// An instant that rolls an ordinary six-sided die.
const DIE: &str = names::SIX_SIDED_DIE;
const BEARS: &str = names::GRIZZLY_BEARS;
/// Two creatures that never attack, so no turn asks about it.
const FIRE: &str = names::WALL_OF_FIRE;
const WATER: &str = names::WALL_OF_WATER;
const GIANT: &str = names::HILL_GIANT;
const SHOCK: &str = names::SHOCK;
const BOLT: &str = names::LIGHTNING_BOLT;
const SHATTER: &str = names::SHATTER;
const FLICKER: &str = names::FLICKER;
const CLOUDSHIFT: &str = names::CLOUDSHIFT;
const MURDER: &str = names::MURDER;
const HEXMAGE: &str = names::VAMPIRE_HEXMAGE;
const TWIDDLE: &str = names::TWIDDLE;
const RIPPLE: &str = names::REALITY_RIPPLE;
/// Copies an ability its controller controls.
const ENGINE: &str = names::LITHOFORM_ENGINE;
const ORRERY: &str = names::VEDALKEN_ORRERY;
const ISLAND: &str = names::ISLAND;
const SWAMP: &str = names::SWAMP;
const MOUNTAIN: &str = names::MOUNTAIN;
const PLAINS: &str = names::PLAINS;

const LONG: &[&str] = &[ISLAND; 8];
const ME: Player = Player(P0);
const THEM: Player = Player(P1);

/// The first player has just rolled a 2 to visit Drop Tower, which gave Grizzly Bears flying, and the
/// other player has a creature that could block it on the ground.
const DROP: Scenario = Scenario::setup()
    .interaction(&[GIANT, CUTTER])
    .battlefield(P0, &[TOWER, BEARS, SWAMP, SWAMP, SWAMP, SWAMP])
    .battlefield(P1, &[GIANT, SWAMP, SWAMP, SWAMP])
    .hand(P0, &[CUTTER])
    .visits(P0, 2);

const DROPS: &[Scenario] = &[
    DROP.titled("a visit to Drop Tower lets Grizzly Bears fly over Hill Giant")
        .actions(&[
            ME.targets(BEARS),
            Resolve,
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(BEARS),
            advance_to(1, TurnStep::PostcombatMain),
            THEM.life(18),
        ]),
    DROP.titled("the other player's ordinary 1 ends the flying Drop Tower gave")
        .interaction(&[GIANT, CUTTER, DIE])
        .hand(P1, &[DIE])
        .rolls(&[1])
        .actions(&[
            ME.targets(BEARS),
            Resolve,
            ME.passes(),
            THEM.casts(DIE),
            THEM.targets(GIANT),
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(BEARS),
            THEM.chooses(DecisionKind::Blocker, GIANT),
            advance_to(1, TurnStep::PostcombatMain),
            THEM.life(20),
        ]),
    DROP.titled("a 2 leaves the flying Drop Tower gave")
        .interaction(&[GIANT, CUTTER, DIE])
        .hand(P1, &[DIE])
        .rolls(&[2])
        .actions(&[
            ME.targets(BEARS),
            Resolve,
            ME.passes(),
            THEM.casts(DIE),
            THEM.targets(GIANT),
            THEM.controls(GIANT, 1),
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(BEARS),
            advance_to(1, TurnStep::PostcombatMain),
            THEM.life(18),
        ]),
    DROP.titled("a 1 rolled to visit Attractions ends the flying Drop Tower gave")
        .rolls(&[1])
        .actions(&[
            ME.targets(BEARS),
            Resolve,
            ME.casts(CUTTER),
            Resolve,
            Resolve,
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(BEARS),
            THEM.chooses(DecisionKind::Blocker, GIANT),
            advance_to(1, TurnStep::PostcombatMain),
            THEM.life(20),
        ]),
];

/// The first player has just rolled a 6 to visit Ferris Wheel, and only the other player has a
/// creature.
const RIDE: Scenario = Scenario::setup()
    .library(P0, LONG)
    .library(P1, LONG)
    .battlefield(
        P0,
        &[WHEEL, SWAMP, SWAMP, SWAMP, SWAMP, SWAMP, SWAMP, SWAMP],
    )
    .battlefield(P1, &[FIRE])
    .visits(P0, 6);

const RIDES: &[Scenario] = &[
    RIDE.titled("Ferris Wheel keeps a creature out until its controller rolls a 3 to visit")
        .interaction(&[FIRE])
        .rolls(&[4, 3])
        .actions(&[
            Resolve,
            THEM.controls(FIRE, 0),
            // Its controller's untap step doesn't phase it in.
            advance_to(2, TurnStep::PrecombatMain),
            THEM.controls(FIRE, 0),
            // A 4 visits Ferris Wheel again, and there is nobody else to ride it.
            advance_to(3, TurnStep::PrecombatMain),
            stack(0),
            THEM.controls(FIRE, 0),
            advance_to(5, TurnStep::PrecombatMain),
            THEM.controls(FIRE, 1),
        ]),
    RIDE.titled("neither an ordinary 1 nor another player's visit ends a ride")
        .interaction(&[FIRE, WATER, DIE, BOOTH])
        .battlefield(P0, &[WHEEL, SWAMP, SWAMP, SWAMP, SWAMP, WATER])
        .battlefield(P1, &[FIRE, BOOTH])
        .hand(P0, &[DIE])
        .rolls(&[1, 1, 3])
        .actions(&[
            ME.targets(FIRE),
            Resolve,
            ME.casts(DIE),
            Resolve,
            THEM.controls(FIRE, 0),
            advance_to(2, TurnStep::PrecombatMain),
            THEM.controls(FIRE, 0),
            advance_to(3, TurnStep::PrecombatMain),
            THEM.controls(FIRE, 1),
        ]),
    RIDE.titled("a ride goes on after Ferris Wheel is destroyed, until a visit roll of 2")
        .interaction(&[FIRE, SHATTER, CUTTER])
        .battlefield(P0, &[WHEEL, SWAMP, SWAMP, SWAMP, SWAMP, MOUNTAIN, MOUNTAIN])
        .hand(P0, &[SHATTER, CUTTER])
        .rolls(&[2])
        .actions(&[
            Resolve,
            ME.casts(SHATTER),
            Resolve,
            ME.controls(WHEEL, 0),
            THEM.controls(FIRE, 0),
            ME.casts(CUTTER),
            Resolve,
            Resolve,
            THEM.controls(FIRE, 1),
        ]),
    RIDE.titled("a visit roll of 2 in response leaves nobody to ride Ferris Wheel")
        .interaction(&[FIRE, ORRERY, CUTTER])
        .battlefield(P0, &[WHEEL, ORRERY, SWAMP, SWAMP, SWAMP, SWAMP])
        .hand(P0, &[CUTTER])
        .rolls(&[2])
        .actions(&[
            stack(1),
            ME.casts(CUTTER),
            Resolve,
            Resolve,
            stack(1),
            Resolve,
            stack(0),
            THEM.controls(FIRE, 1),
        ]),
    // CR 610.4c is about an ability that triggered before the roll. The copy is put on the stack after.
    RIDE.titled("a copy of a Ferris Wheel ability made after the roll still starts a ride")
        .interaction(&[FIRE, ORRERY, CUTTER, ENGINE])
        .battlefield(
            P0,
            &[
                WHEEL, ORRERY, ENGINE, SWAMP, SWAMP, SWAMP, SWAMP, SWAMP, SWAMP,
            ],
        )
        .hand(P0, &[CUTTER])
        .rolls(&[2])
        .actions(&[
            stack(1),
            ME.casts(CUTTER),
            Resolve,
            Resolve,
            ME.activates(ENGINE, 0),
            stack(2),
            Resolve,
            ME.targets(FIRE),
            stack(2),
            Resolve,
            THEM.controls(FIRE, 0),
            Resolve,
            stack(0),
        ]),
    RIDE.titled("a creature that rode Ferris Wheel is no target of its next visit")
        .interaction(&[FIRE])
        .rolls(&[3, 6])
        .actions(&[
            Resolve,
            advance_to(3, TurnStep::PrecombatMain),
            THEM.controls(FIRE, 1),
            advance_to(5, TurnStep::PrecombatMain),
            stack(0),
            THEM.controls(FIRE, 1),
        ]),
    RIDE.titled("a creature that left and returned may ride Ferris Wheel again")
        .interaction(&[FIRE, CLOUDSHIFT])
        .battlefield(P0, &[WHEEL, FIRE, PLAINS])
        .battlefield(P1, &[])
        .hand(P0, &[CLOUDSHIFT])
        .rolls(&[3, 6])
        .actions(&[
            Resolve,
            ME.controls(FIRE, 0),
            advance_to(3, TurnStep::PrecombatMain),
            ME.controls(FIRE, 1),
            ME.casts(CLOUDSHIFT),
            Resolve,
            advance_to(5, TurnStep::PrecombatMain),
            stack(1),
            Resolve,
            ME.controls(FIRE, 0),
        ]),
    RIDE.titled("a Ferris Wheel that left and returned takes a creature that rode it before")
        .interaction(&[FIRE, FLICKER])
        .battlefield(P0, &[WHEEL, PLAINS, PLAINS])
        .hand(P0, &[FLICKER])
        .rolls(&[3, 6])
        .actions(&[
            Resolve,
            ME.casts(FLICKER),
            ME.targets(WHEEL),
            Resolve,
            ME.controls(WHEEL, 1),
            // The ride of the one that left goes on.
            THEM.controls(FIRE, 0),
            advance_to(3, TurnStep::PrecombatMain),
            THEM.controls(FIRE, 1),
            advance_to(5, TurnStep::PrecombatMain),
            stack(1),
            Resolve,
            THEM.controls(FIRE, 0),
        ]),
    RIDE.titled("two Ferris Wheels each remember only the creature they took")
        .interaction(&[FIRE, WATER])
        .battlefield(P0, &[WHEEL, WHEEL])
        .battlefield(P1, &[FIRE, WATER])
        .rolls(&[3, 6])
        .actions(&[
            ME.targets(FIRE),
            ME.targets(WATER),
            Resolve,
            Resolve,
            THEM.controls(FIRE, 0),
            THEM.controls(WATER, 0),
            advance_to(3, TurnStep::PrecombatMain),
            THEM.controls(FIRE, 1),
            THEM.controls(WATER, 1),
            advance_to(5, TurnStep::Draw),
            ME.passes(),
            // Each has the creature that the other took as its one legal target.
            ME.chooses(DecisionKind::TriggerOrder, WHEEL),
            stack(2),
            Resolve,
            Resolve,
            THEM.controls(FIRE, 0),
            THEM.controls(WATER, 0),
        ]),
];

/// Myra the Magnificent, Information Booth and a Shock in the graveyard. A visit to Information Booth
/// also draws a card.
const TRICK: Scenario = Scenario::setup()
    .library(P0, LONG)
    .library(P1, LONG)
    .battlefield(P0, &[MYRA, BOOTH, ISLAND])
    .graveyard(P0, &[SHOCK]);

/// Myra exiles Shock, for which 1 is the only X, for a midway counter on Information Booth.
const LINKED: [Action; 4] = [
    ME.activates(MYRA, 1),
    Resolve,
    ME.has(Zone::Exile, SHOCK, 1),
    ME.counters(BOOTH, CounterKind::Midway, 1),
];

const TRICKS: &[Scenario] = &[
    Scenario::new("Myra the Magnificent opens an Attraction for an instant cast from hand")
        .interaction(&[SHOCK, BOOTH])
        .battlefield(P0, &[MYRA, MOUNTAIN])
        .hand(P0, &[SHOCK])
        .attractions(P0, &[vellum_card::AttractionPrint(49)])
        .actions(&[
            ME.casts(SHOCK),
            ME.targets_player(THEM),
            stack(2),
            Resolve,
            ME.controls(BOOTH, 1),
        ]),
    TRICK
        .titled("each visit casts a copy of the card Myra the Magnificent exiled")
        .interaction(&[SHOCK, BOOTH])
        .rolls(&[1, 6])
        .actions(&[
            LINKED[0],
            LINKED[1],
            LINKED[2],
            LINKED[3],
            // A 1 visits nothing.
            advance_to(3, TurnStep::PrecombatMain),
            stack(0),
            advance_to(3, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.done_attacking(),
            advance_to(5, TurnStep::Draw),
            ME.passes(),
            ME.chooses(DecisionKind::TriggerOrder, BOOTH),
            Resolve,
            ME.chooses(DecisionKind::CastOffer, SHOCK),
            ME.targets_player(THEM),
            Resolve,
            THEM.life(18),
            ME.has(Zone::Exile, SHOCK, 1),
        ]),
    TRICK
        .titled("a visit copies the card after Myra and the midway counter are gone")
        .interaction(&[SHOCK, BOOTH, MURDER, HEXMAGE])
        .battlefield(P0, &[MYRA, BOOTH, ISLAND, SWAMP, SWAMP, SWAMP, HEXMAGE])
        .hand(P0, &[MURDER])
        .rolls(&[6])
        .actions(&[
            LINKED[0],
            LINKED[1],
            LINKED[2],
            LINKED[3],
            ME.activates(HEXMAGE, 0),
            ME.targets(BOOTH),
            Resolve,
            ME.counters(BOOTH, CounterKind::Midway, 0),
            ME.casts(MURDER),
            // Myra's own trigger, and then the spell.
            Resolve,
            Resolve,
            ME.controls(MYRA, 0),
            advance_to(3, TurnStep::Draw),
            ME.passes(),
            ME.chooses(DecisionKind::TriggerOrder, BOOTH),
            Resolve,
            ME.chooses(DecisionKind::CastOffer, SHOCK),
            ME.targets_player(THEM),
            Resolve,
            THEM.life(18),
        ]),
    TRICK
        .titled("an Attraction that left and returned copies nothing for Myra the Magnificent")
        .interaction(&[SHOCK, BOOTH, FLICKER])
        .battlefield(P0, &[MYRA, BOOTH, ISLAND, PLAINS, PLAINS])
        .hand(P0, &[FLICKER])
        .rolls(&[6])
        .actions(&[
            LINKED[0],
            LINKED[1],
            LINKED[2],
            LINKED[3],
            ME.casts(FLICKER),
            ME.targets(BOOTH),
            // Myra's own trigger, and then the spell.
            Resolve,
            Resolve,
            ME.controls(BOOTH, 1),
            advance_to(3, TurnStep::PrecombatMain),
            // Information Booth's own ability alone.
            stack(1),
        ]),
    TRICK
        .titled("an Attraction that phased out copies nothing for Myra the Magnificent")
        .interaction(&[SHOCK, BOOTH, RIPPLE])
        .battlefield(P0, &[MYRA, BOOTH, ISLAND, ISLAND, ISLAND])
        .hand(P0, &[RIPPLE])
        .rolls(&[6])
        .actions(&[
            LINKED[0],
            LINKED[1],
            LINKED[2],
            LINKED[3],
            ME.casts(RIPPLE),
            ME.targets(BOOTH),
            // Myra's own trigger, and then the spell.
            Resolve,
            Resolve,
            ME.controls(BOOTH, 0),
            advance_to(3, TurnStep::PrecombatMain),
            ME.counters(BOOTH, CounterKind::Midway, 1),
            // "For as long as" ended as it phased out, so its own ability alone triggers.
            stack(1),
        ]),
    TRICK
        .titled("an Attraction whose midway counter is gone takes a second card")
        .interaction(&[SHOCK, BOLT, BOOTH, HEXMAGE, TWIDDLE])
        .battlefield(P0, &[MYRA, BOOTH, ISLAND, ISLAND, ISLAND, HEXMAGE])
        .graveyard(P0, &[SHOCK, BOLT])
        .hand(P0, &[TWIDDLE])
        .rolls(&[6])
        .actions(&[
            LINKED[0],
            ME.targets(SHOCK),
            LINKED[1],
            LINKED[2],
            LINKED[3],
            ME.activates(HEXMAGE, 0),
            ME.targets(BOOTH),
            Resolve,
            ME.casts(TWIDDLE),
            ME.targets(MYRA),
            // Myra's own trigger, and then the spell.
            Resolve,
            Resolve,
            ME.yes(),
            ME.activates(MYRA, 1),
            ME.targets(BOLT),
            Resolve,
            ME.has(Zone::Exile, BOLT, 1),
            ME.counters(BOOTH, CounterKind::Midway, 1),
            advance_to(3, TurnStep::Draw),
            ME.passes(),
            ME.chooses(DecisionKind::TriggerOrder, BOOTH),
            ME.chooses(DecisionKind::TriggerOrder, MYRA),
            // The draw and a copy of each card.
            stack(3),
        ]),
    TRICK
        .titled("with a midway counter on every Attraction Myra the Magnificent only exiles")
        .interaction(&[SHOCK, BOOTH])
        .battlefield(P0, &[MYRA, ISLAND])
        .permanents(
            P0,
            &[Permanent::new(BOOTH).counters(CounterKind::Midway, 1)],
        )
        .rolls(&[6])
        .actions(&[
            LINKED[0],
            LINKED[1],
            LINKED[2],
            LINKED[3],
            advance_to(3, TurnStep::PrecombatMain),
            stack(1),
        ]),
];

pub(crate) static BY_CARD: &[(&str, &[Scenario])] =
    &[(TOWER, DROPS), (WHEEL, RIDES), (MYRA, TRICKS)];
