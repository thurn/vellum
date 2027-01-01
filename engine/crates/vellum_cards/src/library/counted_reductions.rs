//! "Spells you cast this turn that are [colors] cost {X} less to cast, where X is" an amount: a
//! resolved effect reads the amount once, as it begins, and each effect takes its own amount off.
//! With Rowan, Scion of War and Will, Scion of Peace. And a permanent's reduction for each of the
//! two colors it chose that a spell is, with Seal of the Guildpact. And a
//! spell that costs less for what its caster sacrificed, with Dargo, the Shipwrecker. And a spell cast from the graveyard whose own
//! reduction reads that graveyard, which doesn't read the spell, with Hearth Elemental and Drag to
//! the Roots.

use vellum_card::Colors;
use vellum_engine::{TurnStep, Zone};
use vellum_scenario::{Action, Assertion, P0, P1, Scenario};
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
/// "As this artifact enters, choose two colors.", for {5}.
const SEAL: &str = names::SEAL_OF_THE_GUILDPACT;
/// A black, red and green creature for {3}{B}{R}{G}.
const WURM: &str = names::SEGMENTED_WURM;
/// A colorless artifact for {4}.
const CARPET: &str = names::FLYING_CARPET;
/// A red creature for {6}{R} that costs less for sacrificed artifacts and creatures.
const DARGO: &str = names::DARGO_THE_SHIPWRECKER;
/// "Sacrifice a creature: This creature gets +2/+2 until end of turn."
const GHOUL: &str = names::PHYREXIAN_GHOUL;
/// "This spell costs {X} less to cast", for the instant, sorcery and Adventure cards in your
/// graveyard. A creature for {5}{R}.
const HEARTH: &str = names::HEARTH_ELEMENTAL;
/// "Delirium — This spell costs {2} less to cast as long as there are four or more card types
/// among cards in your graveyard." An instant for {2}{B}{G}.
const DRAG: &str = names::DRAG_TO_THE_ROOTS;
/// Lets its controller cast a permanent spell of each type from their graveyard.
const MULDROTHA: &str = names::MULDROTHA_THE_GRAVETIDE;
/// "Each instant and sorcery card in your graveyard has flashback."
const LIER: &str = names::LIER_DISCIPLE_OF_THE_DROWNED;
/// A creature for {0}, which gives its owner something to do, so that they get priority.
const FREE: &str = props::COLORLESS_CREATURE.card;
const ANTHEM: &str = names::GLORIOUS_ANTHEM;
/// "Noncreature spells cost {1} more to cast."
const THALIA: &str = names::THALIA_GUARDIAN_OF_THRABEN;
const ARTIFACT: &str = props::ARTIFACT.card;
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

/// "Each spell you cast costs {1} less to cast for each of the chosen colors it is." Each of the two
/// colors is counted by itself, and only generic mana is taken off ([CR 118.7a]): "They can’t affect
/// the colored or colorless mana components of that cost."
///
/// [CR 118.7a]: https://yawgatog.com/resources/magic-rules/#R1187a
pub const CHOSEN_COLORS: &[Scenario] = &[
    Scenario::new("A spell of both chosen colors costs {2} less")
        .interaction(&[WURM])
        .battlefield(
            P0,
            &[
                ISLAND, ISLAND, ISLAND, ISLAND, ISLAND, ISLAND, SWAMP, MOUNTAIN, FOREST,
            ],
        )
        .hand(P0, &[SEAL, WURM])
        .actions(&[
            ME.casts(SEAL),
            Resolve,
            ME.chooses_color(Colors::RED),
            ME.chooses_color(Colors::GREEN),
            // {1}{B}{R}{G}: every land is needed.
            ME.casts(WURM),
            Resolve,
            ME.controls(WURM, 1),
            ME.tapped(ISLAND, 6),
        ]),
    Scenario::new("A spell of one chosen color costs {1} less and one of none costs no less")
        .interaction(&[DRAGON, CARPET])
        .battlefield(P0, &[MOUNTAIN, MOUNTAIN, MOUNTAIN, MOUNTAIN, MOUNTAIN])
        .hand(P0, &[SEAL, DRAGON, CARPET])
        .library(P0, &[ISLAND, ISLAND, ISLAND])
        .library(P1, &[ISLAND, ISLAND, ISLAND])
        .actions(&[
            ME.casts(SEAL),
            Resolve,
            ME.chooses_color(Colors::RED),
            ME.chooses_color(Colors::GREEN),
            advance_to(3, TurnStep::PrecombatMain),
            // {3}{R}{R}.
            ME.casts(DRAGON),
            ME.tapped(MOUNTAIN, 5),
            Resolve,
            advance_to(5, TurnStep::PrecombatMain),
            // {4}, for a colorless spell.
            ME.casts(CARPET),
            ME.tapped(MOUNTAIN, 4),
            Resolve,
            ME.controls(CARPET, 1),
        ]),
];

/// "This spell costs {2} less to cast for each permanent sacrificed this way and {2} less to cast for
/// each other artifact or creature you've sacrificed this turn." The permanents given up for the
/// spell are chosen before its total cost is determined and sacrificed after (see CR 601.2h), so each
/// reduces it once ([CR 601.2f]): "Once the total cost is determined, any effects that directly
/// affect the total cost are applied. Then the resulting total cost becomes “locked in.”"
///
/// [CR 601.2f]: https://yawgatog.com/resources/magic-rules/#R6012f
pub const SACRIFICES: &[Scenario] = &[Scenario::new(
    "A creature sacrificed earlier and one sacrificed to cast the spell each take {2} off",
)
.interaction(&[GHOUL])
.battlefield(
    P0,
    &[
        GHOUL, BEARS, BEARS, MOUNTAIN, MOUNTAIN, MOUNTAIN, MOUNTAIN, MOUNTAIN,
    ],
)
.hand(P0, &[DARGO])
.actions(&[
    ME.activates(GHOUL, 0),
    ME.picks(BEARS),
    Resolve,
    ME.casts(DARGO),
    ME.picks_up_to(BEARS),
    ME.done_picking(),
    // {2}{R}.
    ME.tapped(MOUNTAIN, 3),
    Resolve,
    ME.controls(DARGO, 1),
    ME.controls(GHOUL, 1),
    ME.has(Zone::Graveyard, BEARS, 2),
])];

/// Whether player 0 can cast `card` from their graveyard now.
const fn castable_from_graveyard(card: &'static str, available: bool) -> Action {
    Action::assert(Assertion::CastAvailable {
        player: P0,
        zone: Zone::Graveyard,
        card,
        available,
    })
}

/// The spell leaves the graveyard before its cost is found ([CR 601.2a]): "a player first moves
/// that card (or that copy of a card) from where it is to the stack." So it isn't one of the
/// cards there that make it cheaper, which the offer to cast it has to know while it is still
/// one of them.
///
/// [CR 601.2a]: https://yawgatog.com/resources/magic-rules/#R6012a
pub const CAST_FROM_GRAVEYARD: &[Scenario] = &[
    Scenario::new("Hearth Elemental in the graveyard doesn't count itself for its own cost")
        .interaction(&[MULDROTHA, BOLT])
        .battlefield(P0, &[MULDROTHA, MOUNTAIN, MOUNTAIN, MOUNTAIN])
        .graveyard(P0, &[HEARTH, BOLT, BOLT])
        .hand(P0, &[FREE])
        .actions(&[castable_from_graveyard(HEARTH, false)]),
    Scenario::new("Two other instants take {2} off Hearth Elemental cast from the graveyard")
        .interaction(&[MULDROTHA, BOLT])
        .battlefield(P0, &[MULDROTHA, MOUNTAIN, MOUNTAIN, MOUNTAIN, MOUNTAIN])
        .graveyard(P0, &[HEARTH, BOLT, BOLT])
        .actions(&[
            ME.casts(HEARTH),
            ME.tapped(MOUNTAIN, 4),
            Resolve,
            ME.controls(HEARTH, 1),
        ]),
];

/// The same of a condition: the instant with flashback is not among the card types that make
/// delirium for it.
pub const DELIRIUM_FROM_GRAVEYARD: &[Scenario] = &[
    Scenario::new(
        "Drag to the Roots in the graveyard isn't the fourth card type for its own delirium",
    )
    .interaction(&[LIER])
    .battlefield(P0, &[LIER, SWAMP, FOREST])
    .battlefield(P1, &[BEARS])
    .graveyard(P0, &[DRAG, MOUNTAIN, BEARS, ARTIFACT])
    .hand(P0, &[FREE])
    .actions(&[castable_from_graveyard(DRAG, false)]),
    Scenario::new("Four other card types make delirium for Drag to the Roots in the graveyard")
        .interaction(&[LIER, ANTHEM])
        .battlefield(P0, &[LIER, SWAMP, FOREST])
        .battlefield(P1, &[BEARS])
        .graveyard(P0, &[DRAG, MOUNTAIN, BEARS, ARTIFACT, ANTHEM])
        .actions(&[
            ME.casts(DRAG),
            ME.targets(BEARS),
            ME.tapped(SWAMP, 1),
            ME.tapped(FOREST, 1),
            Resolve,
            THEM.controls(BEARS, 0),
        ]),
    // A tax leaves more generic mana than delirium takes off, so it takes {2} and no more.
    Scenario::new("Delirium takes only {2} off a taxed Drag to the Roots")
        .interaction(&[ANTHEM, THALIA])
        .battlefield(P0, &[SWAMP, FOREST, FOREST])
        .battlefield(P1, &[BEARS, THALIA])
        .graveyard(P0, &[MOUNTAIN, BEARS, ARTIFACT, ANTHEM])
        .hand(P0, &[DRAG])
        .actions(&[
            ME.casts(DRAG),
            ME.targets(BEARS),
            ME.tapped(SWAMP, 1),
            ME.tapped(FOREST, 2),
            Resolve,
            THEM.controls(BEARS, 0),
        ]),
];

pub(crate) static BY_CARD: &[(&str, &[Scenario])] = &[
    (ROWAN, LIFE_LOST),
    (WILL, LIFE_GAINED),
    (SEAL, CHOSEN_COLORS),
    (DARGO, SACRIFICES),
    (HEARTH, CAST_FROM_GRAVEYARD),
    (DRAG, DELIRIUM_FROM_GRAVEYARD),
];
