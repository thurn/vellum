//! "If a source would deal damage to the chosen player or a permanent they control, it deals double
//! that damage instead" ([`vellum_card::DamageMatch`] of [`vellum_card::Players::Chosen`]), and
//! "Destroy all creatures with power greater than target creature's power"
//! ([`vellum_card::StatValue::Amount`] of a target's [`vellum_card::Amount::Power`]).

use vellum_engine::{DecisionKind, TurnStep, Zone};
use vellum_scenario::{P0, P1, P2, Scenario};
use vellum_scenario_types::{ME, Player, Resolve, THEM, advance_to, stack};

use super::multiplayer::{ADELINE, POD, REKI, URZA};
use crate::{names, props};

const NEMESIS: &str = names::SAWHORN_NEMESIS;
const MIGHTY: &str = names::FELL_THE_MIGHTY;
const SHOCK: &str = names::SHOCK;
const BOLT: &str = names::LIGHTNING_BOLT;
const PYROCLASM: &str = names::PYROCLASM;
const TREASON: &str = names::ACT_OF_TREASON;
const GROWTH: &str = names::GIANT_GROWTH;
const MOUNTAIN: &str = names::MOUNTAIN;
const PLAINS: &str = names::PLAINS;
/// Loyalty 3.
const WALKER: &str = props::PLANESWALKER.card;
/// A 2/2.
const BEAR: &str = props::GREEN_CREATURE.card;
/// A 4/4.
const BALOTH: &str = names::RUMBLING_BALOTH;
/// A 6/6 with trample.
const DREADMAW: &str = names::COLOSSAL_DREADMAW;
/// A 4/4 with flying.
const ANGEL: &str = names::SERRA_ANGEL;
/// A 0/2.
const THOPTER: &str = names::ORNITHOPTER;
/// A -1/3.
const RUMBLER: &str = names::CHAR_RUMBLER;
/// A 2/3 with "Other artifact creatures you control get +1/+1."
const CHIEF: &str = names::CHIEF_OF_THE_FOUNDRY;

/// The choice belongs to the permanent with the ability ([CR 607.2d]), whoever controls that
/// permanent, and "they" is the chosen player alone.
///
/// [CR 607.2d]: https://yawgatog.com/resources/magic-rules/#R6072d
pub const DOUBLED_FOR_THE_CHOSEN_PLAYER: &[Scenario] = &[
    Scenario::new("Sawhorn Nemesis doubles damage to the chosen opponent and not to me")
        .interaction(&[SHOCK])
        .battlefield(P0, &[MOUNTAIN; 6])
        .hand(P0, &[NEMESIS, SHOCK, SHOCK])
        .actions(&[
            ME.casts(NEMESIS),
            Resolve,
            ME.chooses_player(THEM),
            ME.casts(SHOCK),
            ME.targets_player(THEM),
            Resolve,
            THEM.life(16),
            ME.casts(SHOCK),
            ME.targets_player(ME),
            Resolve,
            ME.life(18),
        ]),
    Scenario::new("Sawhorn Nemesis doubles damage to me when I choose myself")
        .interaction(&[SHOCK])
        .battlefield(P0, &[MOUNTAIN; 6])
        .hand(P0, &[NEMESIS, SHOCK, SHOCK])
        .actions(&[
            ME.casts(NEMESIS),
            Resolve,
            ME.chooses_player(ME),
            ME.casts(SHOCK),
            ME.targets_player(THEM),
            Resolve,
            THEM.life(18),
            ME.casts(SHOCK),
            ME.targets(NEMESIS),
            Resolve,
            // Doubled to 4, the toughness of the Nemesis itself.
            ME.has(Zone::Graveyard, NEMESIS, 1),
        ]),
    Scenario::new("Sawhorn Nemesis doubles damage to a planeswalker of the chosen player")
        .interaction(&[SHOCK])
        .battlefield(P0, &[MOUNTAIN; 5])
        .hand(P0, &[NEMESIS, SHOCK])
        .battlefield(P1, &[WALKER])
        .actions(&[
            ME.casts(NEMESIS),
            Resolve,
            ME.chooses_player(THEM),
            ME.casts(SHOCK),
            ME.targets(WALKER),
            Resolve,
            THEM.has(Zone::Graveyard, WALKER, 1),
        ]),
    Scenario::new("Pyroclasm with Sawhorn Nemesis kills only the chosen player's Baloth")
        .interaction(&[PYROCLASM, BALOTH])
        .battlefield(
            P0,
            &[
                MOUNTAIN, MOUNTAIN, MOUNTAIN, MOUNTAIN, MOUNTAIN, MOUNTAIN, BALOTH,
            ],
        )
        .hand(P0, &[NEMESIS, PYROCLASM])
        .battlefield(P1, &[BALOTH])
        .actions(&[
            ME.casts(NEMESIS),
            Resolve,
            ME.chooses_player(THEM),
            ME.casts(PYROCLASM),
            Resolve,
            THEM.has(Zone::Graveyard, BALOTH, 1),
            ME.controls(BALOTH, 1),
            ME.controls(NEMESIS, 1),
        ]),
    Scenario::new("a creature taken from the chosen player is dealt no double damage")
        .interaction(&[TREASON, SHOCK, BALOTH])
        .battlefield(P0, &[MOUNTAIN; 8])
        .hand(P0, &[NEMESIS, TREASON, SHOCK])
        .battlefield(P1, &[BALOTH])
        .actions(&[
            ME.casts(NEMESIS),
            Resolve,
            ME.chooses_player(THEM),
            ME.casts(TREASON),
            ME.targets(BALOTH),
            Resolve,
            ME.casts(SHOCK),
            ME.targets(BALOTH),
            Resolve,
            ME.controls(BALOTH, 1),
        ]),
    Scenario::new("Sawhorn Nemesis keeps its chosen player under another's control")
        .interaction(&[TREASON, SHOCK])
        .battlefield(P0, &[MOUNTAIN; 4])
        .hand(P0, &[NEMESIS])
        .library(P1, &[names::ISLAND; 2])
        .battlefield(P1, &[MOUNTAIN; 5])
        .hand(P1, &[TREASON, SHOCK, SHOCK])
        .actions(&[
            ME.casts(NEMESIS),
            Resolve,
            ME.chooses_player(THEM),
            advance_to(2, TurnStep::PrecombatMain),
            THEM.casts(TREASON),
            Resolve,
            THEM.casts(SHOCK),
            THEM.targets_player(THEM),
            Resolve,
            THEM.life(16),
            THEM.casts(SHOCK),
            THEM.targets_player(ME),
            Resolve,
            ME.life(18),
        ]),
    Scenario::new("two Sawhorn Nemeses that chose one player quadruple the damage")
        .interaction(&[SHOCK])
        .battlefield(P0, &[MOUNTAIN; 9])
        .hand(P0, &[NEMESIS, NEMESIS, SHOCK])
        .actions(&[
            ME.casts(NEMESIS),
            Resolve,
            ME.chooses_player(THEM),
            ME.casts(NEMESIS),
            Resolve,
            ME.chooses_player(THEM),
            ME.casts(SHOCK),
            ME.targets_player(THEM),
            Resolve,
            THEM.life(12),
        ]),
    Scenario::new("two Sawhorn Nemeses that chose different players each double once")
        .interaction(&[SHOCK])
        .battlefield(P0, &[MOUNTAIN; 10])
        .hand(P0, &[NEMESIS, NEMESIS, SHOCK, SHOCK])
        .actions(&[
            ME.casts(NEMESIS),
            Resolve,
            ME.chooses_player(THEM),
            ME.casts(NEMESIS),
            Resolve,
            ME.chooses_player(ME),
            ME.casts(SHOCK),
            ME.targets_player(THEM),
            Resolve,
            THEM.life(16),
            ME.casts(SHOCK),
            ME.targets_player(ME),
            Resolve,
            ME.life(16),
        ]),
    // Trample damage is assigned before it is doubled: 2 to the blocker and 4 to the player.
    Scenario::new("Sawhorn Nemesis doubles trample damage after it is assigned")
        .interaction(&[DREADMAW])
        .battlefield(P0, &[MOUNTAIN, MOUNTAIN, MOUNTAIN, MOUNTAIN, DREADMAW])
        .hand(P0, &[NEMESIS])
        .battlefield(P1, &[BEAR])
        .actions(&[
            ME.casts(NEMESIS),
            Resolve,
            ME.chooses_player(THEM),
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(DREADMAW),
            THEM.chooses(DecisionKind::Blocker, BEAR),
            advance_to(1, TurnStep::PostcombatMain),
            THEM.has(Zone::Graveyard, BEAR, 1),
            THEM.life(12),
        ]),
    POD.titled("Sawhorn Nemesis doubles damage to the one opponent it chose")
        .interaction(&[SHOCK, ADELINE, URZA, REKI])
        .battlefield(P0, &[MOUNTAIN; 7])
        .hand(P0, &[NEMESIS, SHOCK, SHOCK, SHOCK])
        .actions(&[
            ME.casts(NEMESIS),
            Resolve,
            ME.chooses_player(Player(P2)),
            ME.casts(SHOCK),
            ME.targets_player(Player(P2)),
            Resolve,
            Player(P2).life(36),
            ME.casts(SHOCK),
            ME.targets_player(THEM),
            Resolve,
            THEM.life(38),
            ME.casts(SHOCK),
            ME.targets_player(ME),
            Resolve,
            ME.life(38),
        ]),
];

/// The target's power is read once, as the spell resolves ([CR 608.2h]): "If an effect requires
/// information from the game (such as the number of creatures on the battlefield), the answer is
/// determined only once, when the effect is applied."
///
/// [CR 608.2h]: https://yawgatog.com/resources/magic-rules/#R6082h
pub const STRONGER_THAN_THE_TARGET: &[Scenario] = &[
    Scenario::new("Fell the Mighty destroys each player's stronger creatures only")
        .interaction(&[BALOTH, ANGEL])
        .battlefield(P0, &[PLAINS, PLAINS, PLAINS, PLAINS, PLAINS, BALOTH, BEAR])
        .hand(P0, &[MIGHTY])
        .battlefield(P1, &[ANGEL, props::VANILLA.card, THOPTER])
        .actions(&[
            ME.casts(MIGHTY),
            ME.targets(BEAR),
            Resolve,
            ME.has(Zone::Graveyard, BALOTH, 1),
            THEM.has(Zone::Graveyard, ANGEL, 1),
            ME.controls(BEAR, 1),
            // Power 2 is not greater than power 2.
            THEM.controls(props::VANILLA.card, 1),
            THEM.controls(THOPTER, 1),
        ]),
    Scenario::new("Fell the Mighty reads the power its target has as it resolves")
        .interaction(&[GROWTH, ANGEL, DREADMAW])
        .battlefield(P0, &[PLAINS; 5])
        .hand(P0, &[MIGHTY])
        .battlefield(P1, &[names::FOREST, BEAR, ANGEL, DREADMAW])
        .hand(P1, &[GROWTH])
        .actions(&[
            ME.casts(MIGHTY),
            ME.targets(BEAR),
            THEM.casts(GROWTH),
            THEM.targets(BEAR),
            // Nobody can answer again, so both spells resolve.
            Resolve,
            THEM.has(Zone::Graveyard, DREADMAW, 1),
            THEM.controls(ANGEL, 1),
            THEM.controls(BEAR, 1),
        ]),
    // CR 107.1b: "If a calculation or comparison needs to use a negative value, it does so."
    Scenario::new("Fell the Mighty compares with a negative power")
        .interaction(&[RUMBLER])
        .battlefield(P0, &[PLAINS; 5])
        .hand(P0, &[MIGHTY])
        .battlefield(P1, &[RUMBLER, THOPTER])
        .actions(&[
            ME.casts(MIGHTY),
            ME.targets(RUMBLER),
            Resolve,
            THEM.has(Zone::Graveyard, THOPTER, 1),
            THEM.controls(RUMBLER, 1),
        ]),
    Scenario::new("Fell the Mighty destroys nothing once its target has left")
        .interaction(&[BOLT, ANGEL])
        .battlefield(P0, &[PLAINS; 5])
        .hand(P0, &[MIGHTY])
        .battlefield(P1, &[MOUNTAIN, BEAR, ANGEL])
        .hand(P1, &[BOLT])
        .actions(&[
            ME.casts(MIGHTY),
            ME.targets(BEAR),
            THEM.casts(BOLT),
            THEM.targets(BEAR),
            Resolve,
            THEM.has(Zone::Graveyard, BEAR, 1),
            stack(0),
            THEM.controls(ANGEL, 1),
        ]),
    // Each Chief is a 3/4 beside the other and would be a 2/3 alone, so destroying them one at a
    // time would leave the second.
    Scenario::new("Fell the Mighty destroys two Chiefs of the Foundry at once")
        .interaction(&[CHIEF])
        .battlefield(P0, &[PLAINS, PLAINS, PLAINS, PLAINS, PLAINS, BEAR])
        .hand(P0, &[MIGHTY])
        .battlefield(P1, &[CHIEF, CHIEF])
        .actions(&[
            ME.casts(MIGHTY),
            ME.targets(BEAR),
            Resolve,
            THEM.has(Zone::Graveyard, CHIEF, 2),
        ]),
    POD.titled("Fell the Mighty destroys the stronger creatures of all three players")
        .interaction(&[BALOTH, ANGEL, ADELINE, URZA, REKI])
        .battlefield(P0, &[PLAINS, PLAINS, PLAINS, PLAINS, PLAINS, BALOTH])
        .hand(P0, &[MIGHTY])
        .battlefield(P1, &[BEAR])
        .battlefield(P2, &[ANGEL])
        .actions(&[
            ME.casts(MIGHTY),
            ME.targets(BEAR),
            Resolve,
            ME.has(Zone::Graveyard, BALOTH, 1),
            Player(P2).has(Zone::Graveyard, ANGEL, 1),
            THEM.controls(BEAR, 1),
        ]),
];

pub(crate) static BY_CARD: &[(&str, &[Scenario])] = &[
    (NEMESIS, DOUBLED_FOR_THE_CHOSEN_PLAYER),
    (MIGHTY, STRONGER_THAN_THE_TARGET),
];
