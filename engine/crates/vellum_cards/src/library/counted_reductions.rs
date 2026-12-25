//! "Spells you cast this turn that are [colors] cost {X} less to cast, where X is" an amount: a
//! resolved effect reads the amount once, as it begins, and each effect takes its own amount off.
//! With Rowan, Scion of War and Will, Scion of Peace.

use vellum_engine::TurnStep;
use vellum_scenario::{P0, P1, Scenario};
use vellum_scenario_types::{ME, Resolve, THEM, advance_to};

use crate::{names, props};

const ROWAN: &str = names::ROWAN_SCION_OF_WAR;
const WILL: &str = names::WILL_SCION_OF_PEACE;
/// "Deals 3 damage to any target.", for {R}.
const BOLT: &str = names::LIGHTNING_BOLT;
/// "Untap all creatures you control.", for {G}.
const VITALIZE: &str = names::VITALIZE;
/// A red creature for {4}{R}{R}.
const DRAGON: &str = names::SHIVAN_DRAGON;
/// A black creature for {3}{B}{B}.
const ABOMINATION: &str = names::ABOMINATION;
/// "You gain 5 life.", for {W}.
const BLESSING: &str = names::CHAPLAINS_BLESSING;
/// "You gain 7 life.", for {2}{W}{W}.
const MERCY: &str = names::ANGELS_MERCY;
/// "Untap all nonland permanents you control.", for {1}{U}.
const REVERSAL: &str = names::DRAMATIC_REVERSAL;
const BEARS: &str = props::GREEN_CREATURE.card;
const ISLAND: &str = names::ISLAND;
const MOUNTAIN: &str = names::MOUNTAIN;
const FOREST: &str = names::FOREST;
const PLAINS: &str = names::PLAINS;
const SWAMP: &str = names::SWAMP;

/// The amount is the life lost before the ability resolves ([CR 608.2h]): "the answer is
/// determined only once, when the effect is applied." It takes off generic mana alone
/// ([CR 118.7a]): "They can’t affect the colored or colorless mana components of that cost."
///
/// [CR 118.7a]: https://yawgatog.com/resources/magic-rules/#R1187a
/// [CR 608.2h]: https://yawgatog.com/resources/magic-rules/#R6082h
pub const LIFE_LOST: &[Scenario] = &[
    Scenario::new("A red spell costs less by the 3 life its caster lost this turn")
        .interaction(&[BOLT, DRAGON])
        .battlefield(P0, &[ROWAN, MOUNTAIN, MOUNTAIN, MOUNTAIN, MOUNTAIN])
        .hand(P0, &[BOLT, DRAGON])
        .actions(&[
            ME.casts(BOLT),
            ME.targets_player(ME),
            Resolve,
            ME.life(17),
            ME.activates(ROWAN, 0),
            Resolve,
            // {1}{R}{R}, and {R} for the damage.
            ME.casts(DRAGON),
            ME.tapped(MOUNTAIN, 4),
            Resolve,
            ME.controls(DRAGON, 1),
        ]),
    Scenario::new("A black spell keeps its colored mana when more life was lost than it asks for")
        .interaction(&[BOLT, ABOMINATION])
        .battlefield(P0, &[ROWAN, MOUNTAIN, MOUNTAIN, SWAMP, SWAMP, SWAMP, SWAMP])
        .hand(P0, &[BOLT, BOLT, ABOMINATION])
        .actions(&[
            ME.casts(BOLT),
            ME.targets_player(ME),
            Resolve,
            ME.casts(BOLT),
            ME.targets_player(ME),
            Resolve,
            ME.life(14),
            ME.activates(ROWAN, 0),
            Resolve,
            ME.casts(ABOMINATION),
            ME.tapped(SWAMP, 2),
        ]),
    Scenario::new("Life lost after the ability resolved takes nothing more off")
        .interaction(&[BOLT, DRAGON])
        .battlefield(
            P0,
            &[
                ROWAN, MOUNTAIN, MOUNTAIN, MOUNTAIN, MOUNTAIN, MOUNTAIN, MOUNTAIN,
            ],
        )
        .hand(P0, &[BOLT, BOLT, DRAGON])
        .actions(&[
            ME.casts(BOLT),
            ME.targets_player(ME),
            Resolve,
            ME.activates(ROWAN, 0),
            Resolve,
            ME.casts(BOLT),
            ME.targets_player(ME),
            Resolve,
            ME.life(14),
            // Still {1}{R}{R}, with {R} for each of the two instants.
            ME.casts(DRAGON),
            ME.tapped(MOUNTAIN, 5),
        ]),
    Scenario::new("The ability used twice in a turn takes both amounts off")
        .interaction(&[BOLT, DRAGON, VITALIZE])
        .battlefield(P0, &[ROWAN, FOREST, MOUNTAIN, MOUNTAIN, MOUNTAIN, MOUNTAIN])
        .hand(P0, &[BOLT, VITALIZE, DRAGON])
        .actions(&[
            ME.casts(BOLT),
            ME.targets_player(ME),
            Resolve,
            ME.activates(ROWAN, 0),
            Resolve,
            ME.casts(VITALIZE),
            Resolve,
            ME.activates(ROWAN, 0),
            Resolve,
            // {R}{R}, and {R} for the damage.
            ME.casts(DRAGON),
            ME.tapped(MOUNTAIN, 3),
        ]),
    Scenario::new("A green spell costs as much as before")
        .interaction(&[BOLT])
        .battlefield(P0, &[ROWAN, MOUNTAIN, FOREST, FOREST])
        .hand(P0, &[BOLT, BEARS])
        .actions(&[
            ME.casts(BOLT),
            ME.targets_player(ME),
            Resolve,
            ME.activates(ROWAN, 0),
            Resolve,
            ME.casts(BEARS),
            ME.tapped(FOREST, 2),
        ]),
    Scenario::new("Life that an opponent lost takes nothing off")
        .interaction(&[BOLT, ABOMINATION])
        .battlefield(P0, &[ROWAN, MOUNTAIN, SWAMP, SWAMP, SWAMP, SWAMP, SWAMP])
        .hand(P0, &[BOLT, ABOMINATION])
        .actions(&[
            ME.casts(BOLT),
            ME.targets_player(THEM),
            Resolve,
            THEM.life(17),
            ME.activates(ROWAN, 0),
            Resolve,
            ME.casts(ABOMINATION),
            ME.tapped(SWAMP, 5),
        ]),
    Scenario::new("A spell costs its full mana again on the caster's next turn")
        .interaction(&[BOLT, ABOMINATION])
        .battlefield(P0, &[ROWAN, MOUNTAIN, SWAMP, SWAMP, SWAMP, SWAMP])
        .hand(P0, &[BOLT, ABOMINATION])
        .library(P0, &[ISLAND; 3])
        .library(P1, &[ISLAND; 3])
        .actions(&[
            ME.casts(BOLT),
            ME.targets_player(ME),
            Resolve,
            ME.activates(ROWAN, 0),
            Resolve,
            advance_to(3, TurnStep::PrecombatMain),
            ME.casts(ABOMINATION),
            ME.tapped(SWAMP, 4),
            ME.tapped(MOUNTAIN, 1),
        ]),
];

/// The same of the life gained this turn, for white and blue spells.
pub const LIFE_GAINED: &[Scenario] = &[
    Scenario::new("A white spell costs only its colored mana after its caster gained 5 life")
        .interaction(&[BLESSING, MERCY])
        .battlefield(P0, &[WILL, PLAINS, PLAINS, PLAINS, PLAINS])
        .hand(P0, &[BLESSING, MERCY])
        .actions(&[
            ME.casts(BLESSING),
            Resolve,
            ME.life(25),
            ME.activates(WILL, 0),
            Resolve,
            ME.casts(MERCY),
            ME.tapped(PLAINS, 3),
            Resolve,
            ME.life(32),
        ]),
    Scenario::new("A blue spell costs less by the life its caster gained this turn")
        .interaction(&[BLESSING, REVERSAL])
        .battlefield(P0, &[WILL, PLAINS, ISLAND, ISLAND])
        .hand(P0, &[BLESSING, REVERSAL])
        .actions(&[
            ME.casts(BLESSING),
            Resolve,
            ME.activates(WILL, 0),
            Resolve,
            ME.casts(REVERSAL),
            ME.tapped(ISLAND, 1),
            Resolve,
            ME.tapped(WILL, 0),
        ]),
];

pub(crate) static BY_CARD: &[(&str, &[Scenario])] = &[(ROWAN, LIFE_LOST), (WILL, LIFE_GAINED)];
