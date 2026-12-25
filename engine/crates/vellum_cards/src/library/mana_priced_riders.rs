//! Mana from an ability with a price of its own that gives something to the spell it pays for or
//! that only some costs accept: Arena of Glory exerts itself for mana that gives haste, and
//! Rosheen, Roaring Prophet reveals cards for mana that only costs with {X} take.

use vellum_engine::card::ManaColor;
use vellum_engine::{DecisionKind, TurnStep, Zone};
use vellum_scenario::{P0, P1, Scenario};
use vellum_scenario_types::{ME, Pick, Resolve, THEM, advance_to};

use crate::{names, props::Prop};

const ARENA: &str = names::ARENA_OF_GLORY;
const APE: &str = names::KIRD_APE;
const MARAUDER: &str = names::BORDERLAND_MARAUDER;
const BOLT: &str = names::LIGHTNING_BOLT;
const FODDER: &str = names::DRAGON_FODDER;
const ROSHEEN: &str = names::ROSHEEN_ROARING_PROPHET;
const BLAZE: &str = names::BLAZE;
const SANGUINATE: &str = names::EXSANGUINATE;
const SHAMAN: &str = names::GORILLA_SHAMAN;
const SIGNET: &str = names::IZZET_SIGNET;

/// The Arena's third ability: "{R}, {T}, Exert this land: Add {R}{R}."
const EXERT: u8 = 2;

/// Rosheen's second ability, which reveals cards for mana.
const REVEAL: u8 = 1;

/// "If any of that mana is spent on a creature spell, it gains haste until end of turn." One of
/// the two mana is enough, and each creature spell that one is spent on gains haste.
const GIVES_HASTE: &[Scenario] = &[
    Scenario::new("The Arena's two mana give haste to two creature spells")
        .battlefield(P0, &[ARENA, names::MOUNTAIN])
        .hand(P0, &[APE, APE])
        .interaction(&[APE])
        .actions(&[
            ME.activates(ARENA, EXERT),
            ME.casts(APE),
            Resolve,
            ME.casts(APE),
            Resolve,
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(APE),
            ME.attacks_with(APE),
            advance_to(1, TurnStep::PostcombatMain),
            THEM.life(18),
        ]),
    Scenario::new("The Arena's mana gives haste to the creature spell and nothing to the instant")
        .battlefield(P0, &[ARENA, names::MOUNTAIN])
        .hand(P0, &[APE, BOLT])
        .interaction(&[APE, BOLT])
        .actions(&[
            ME.activates(ARENA, EXERT),
            ME.casts(BOLT),
            ME.targets_player(THEM),
            Resolve,
            ME.casts(APE),
            Resolve,
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(APE),
            advance_to(1, TurnStep::PostcombatMain),
            THEM.life(16),
        ]),
    Scenario::new("The Arena's own {R} leaves a creature without haste")
        .battlefield(P0, &[ARENA, names::SILVER_MYR, Prop::Flier])
        .hand(P0, &[MARAUDER])
        .interaction(&[MARAUDER, names::SILVER_MYR])
        .actions(&[
            ME.casts(MARAUDER),
            Resolve,
            ME.controls(MARAUDER, 1),
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            // The Flier, or no attack: the Marauder has no haste, and the Myr is tapped.
            ME.deciding(DecisionKind::Attacker, 2),
        ]),
];

/// "{R}, {T}, Exert this land" ([CR 701.43a]): "To exert a permanent, you choose to have it not
/// untap during your next untap step." The cost is paid whether or not the mana is spent.
///
/// [CR 701.43a]: https://yawgatog.com/resources/magic-rules/#R70143a
const EXERTED: &[Scenario] = &[
    Scenario::new("The Arena stays tapped through an untap step though its mana went unspent")
        .battlefield(P0, &[ARENA, names::MOUNTAIN])
        .library(P0, &[names::ISLAND; 4])
        .library(P1, &[names::ISLAND; 4])
        .interaction(&[])
        .actions(&[
            ME.activates(ARENA, EXERT),
            ME.tapped(ARENA, 1),
            advance_to(3, TurnStep::Upkeep),
            ME.tapped(ARENA, 1),
            ME.tapped(names::MOUNTAIN, 0),
            advance_to(5, TurnStep::Upkeep),
            ME.tapped(ARENA, 0),
        ]),
    Scenario::new("A creature spell can be paid for with or without exerting the Arena")
        .battlefield(P0, &[ARENA, names::MOUNTAIN])
        .hand(P0, &[MARAUDER])
        .library(P0, &[names::ISLAND; 4])
        .library(P1, &[names::ISLAND; 4])
        .interaction(&[MARAUDER])
        .actions(&[
            ME.casts(MARAUDER),
            ME.deciding(DecisionKind::PaymentPlan, 2),
            // The first payment taps both lands for {R} each and exerts nothing.
            ME.answers(DecisionKind::PaymentPlan, Pick::Plan { i: 0 }),
            Resolve,
            advance_to(3, TurnStep::Upkeep),
            ME.tapped(ARENA, 0),
        ]),
    Scenario::new("The payment that exerts the Arena gives the creature haste")
        .battlefield(P0, &[ARENA, names::MOUNTAIN])
        .hand(P0, &[MARAUDER])
        .library(P0, &[names::ISLAND; 4])
        .library(P1, &[names::ISLAND; 4])
        .interaction(&[MARAUDER])
        .actions(&[
            ME.casts(MARAUDER),
            ME.answers(DecisionKind::PaymentPlan, Pick::Plan { i: 1 }),
            Resolve,
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(MARAUDER),
            advance_to(1, TurnStep::PostcombatMain),
            THEM.life(17),
            advance_to(3, TurnStep::Upkeep),
            ME.tapped(ARENA, 1),
        ]),
    Scenario::new("A sorcery is paid for without exerting the Arena")
        .battlefield(P0, &[ARENA, names::MOUNTAIN])
        .hand(P0, &[FODDER])
        .library(P0, &[names::ISLAND; 4])
        .library(P1, &[names::ISLAND; 4])
        .interaction(&[FODDER])
        .actions(&[
            ME.casts(FODDER),
            Resolve,
            advance_to(3, TurnStep::Upkeep),
            ME.tapped(ARENA, 0),
        ]),
];

/// "{T}: Reveal any number of cards with {X} in their mana cost in your hand. Add {C}{C} for each
/// card revealed this way."
const REVEALS: &[Scenario] = &[
    Scenario::new("Two cards revealed by hand pay for the X of one of them")
        .battlefield(P0, &[ROSHEEN, names::MOUNTAIN])
        .hand(P0, &[BLAZE, SANGUINATE, APE])
        .interaction(&[APE, BLAZE, SANGUINATE])
        .actions(&[
            ME.activates(ROSHEEN, REVEAL),
            // The two cards with {X}, or no more: never the Ape.
            ME.deciding(DecisionKind::ChooseUpTo, 3),
            ME.picks_up_to(SANGUINATE),
            ME.picks_up_to(BLAZE),
            ME.tapped(ROSHEEN, 1),
            ME.casts(BLAZE),
            ME.x(4),
            ME.targets_player(THEM),
            Resolve,
            THEM.life(16),
        ]),
    Scenario::new("No card need be revealed, for no mana")
        .battlefield(P0, &[ROSHEEN])
        .hand(P0, &[BLAZE])
        .interaction(&[BLAZE])
        .actions(&[
            ME.activates(ROSHEEN, REVEAL),
            ME.done_picking(),
            ME.tapped(ROSHEEN, 1),
            ME.mana(ManaColor::Colorless, 0),
            ME.has(Zone::Hand, BLAZE, 1),
        ]),
    Scenario::new("The spell being cast is not in the hand to be revealed for its own X")
        .battlefield(P0, &[ROSHEEN, names::MOUNTAIN])
        .hand(P0, &[BLAZE, SANGUINATE])
        .interaction(&[BLAZE, SANGUINATE])
        .actions(&[
            ME.casts(BLAZE),
            // X is 0, 1 or 2: Exsanguinate alone is revealed, for {C}{C}.
            ME.deciding(DecisionKind::X, 3),
            ME.x(2),
            ME.targets_player(THEM),
            Resolve,
            THEM.life(18),
            ME.tapped(ROSHEEN, 1),
        ]),
];

/// "Spend this mana only on costs that contain {X}.": of a spell, an activated ability, or an
/// effect that asks for it, with any X. Rosheen is tapped by hand first, because the oracles
/// don't tap it while a cost is being paid.
const COSTS_WITH_X: &[Scenario] = &[
    Scenario::new("Mana for costs with X pays all of an activated ability's cost")
        .battlefield(P0, &[ROSHEEN, SHAMAN, names::MOUNTAIN])
        .battlefield(P1, &[SIGNET])
        .hand(P0, &[BLAZE, SANGUINATE])
        .interaction(&[BLAZE, SANGUINATE, SHAMAN, SIGNET])
        .actions(&[
            ME.activates(ROSHEEN, REVEAL),
            ME.picks_up_to(SANGUINATE),
            ME.picks_up_to(BLAZE),
            // {X}{X}{1} for an X of 2: four mana from two cards, and the Mountain.
            // The one target has mana value 2, so X is 2.
            ME.activates(SHAMAN, 0),
            Resolve,
            THEM.has(Zone::Graveyard, SIGNET, 1),
        ]),
    Scenario::new("Mana for costs with X pays a cost with X where X is 0")
        .battlefield(P0, &[ROSHEEN, SHAMAN])
        .battlefield(P1, &[names::MOX_RUBY])
        .hand(P0, &[BLAZE])
        .interaction(&[BLAZE, SHAMAN, names::MOX_RUBY])
        .actions(&[
            ME.activates(ROSHEEN, REVEAL),
            ME.picks_up_to(BLAZE),
            ME.activates(SHAMAN, 0),
            Resolve,
            THEM.has(Zone::Graveyard, names::MOX_RUBY, 1),
            ME.tapped(ROSHEEN, 1),
        ]),
    Scenario::new("Mana for costs with X pays the X an effect asks for")
        .battlefield(P0, &[ROSHEEN, names::MOUNTAIN])
        .battlefield(P1, &[names::ISLAND; 3])
        .hand(P0, &[APE, BLAZE])
        .hand(P1, &[names::CONDESCEND])
        .library(P1, &[names::ISLAND; 4])
        .interaction(&[APE, BLAZE, names::CONDESCEND])
        .actions(&[
            ME.activates(ROSHEEN, REVEAL),
            ME.picks_up_to(BLAZE),
            ME.casts(APE),
            THEM.casts(names::CONDESCEND),
            THEM.x(2),
            Resolve,
            ME.yes(),
            THEM.done_picking(),
            ME.tapped(ROSHEEN, 1),
        ]),
    Scenario::new("Mana for costs with X pays the X a trigger offers to pay")
        .battlefield(P0, &[ROSHEEN, names::PLAINS, names::PLAINS, names::PLAINS])
        .hand(P0, &[names::DECREE_OF_JUSTICE, BLAZE])
        .library(P0, &[names::ISLAND; 4])
        .interaction(&[BLAZE, names::DECREE_OF_JUSTICE])
        .actions(&[
            ME.activates(ROSHEEN, REVEAL),
            ME.picks_up_to(BLAZE),
            // The Decree has {X} in its mana cost too, and stays unrevealed.
            ME.done_picking(),
            ME.activates(names::DECREE_OF_JUSTICE, 1),
            Resolve,
            ME.yes(),
            ME.x(2),
            ME.controls("Soldier Token", 2),
            ME.tapped(ROSHEEN, 1),
        ]),
];

/// "You may put a card with {X} in its mana cost from among them into your hand."
const MILLED: &[Scenario] = &[
    Scenario::new("A card with X among the six milled goes to the hand")
        .battlefield(
            P0,
            &[
                names::MOUNTAIN,
                names::MOUNTAIN,
                names::FOREST,
                names::FOREST,
            ],
        )
        .hand(P0, &[ROSHEEN])
        .library(P0, &[BLAZE, APE, APE, APE, APE, APE, BOLT])
        .interaction(&[APE, BOLT, BLAZE])
        .actions(&[
            ME.casts(ROSHEEN),
            Resolve,
            Resolve,
            ME.yes(),
            ME.has(Zone::Hand, BLAZE, 1),
            ME.has(Zone::Graveyard, APE, 5),
            ME.has(Zone::Library, BOLT, 1),
        ]),
];

pub(crate) static BY_CARD: &[(&str, &[Scenario])] = &[
    (ARENA, GIVES_HASTE),
    (ARENA, EXERTED),
    (ROSHEEN, REVEALS),
    (ROSHEEN, COSTS_WITH_X),
    (ROSHEEN, MILLED),
];
