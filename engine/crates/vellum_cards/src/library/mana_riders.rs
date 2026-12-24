//! Mana that does something to the spell it is spent on ([CR 106.6]): "Some spells or abilities
//! that produce mana restrict how that mana can be spent, have an additional effect that affects
//! the spell or ability that mana is spent on, or create a delayed triggered ability (see rule
//! 603.7a) that triggers when that mana is spent." And mana that pays for the abilities of
//! sources of a chosen type.
//!
//! [CR 106.6]: https://yawgatog.com/resources/magic-rules/#R1066

use vellum_engine::{DecisionKind, TurnStep, Zone};
use vellum_scenario::{P0, P1, Scenario};
use vellum_scenario_types::{ME, Resolve, THEM, advance_to, stack};

use crate::names;

const ORB: &str = names::CARNELIAN_ORB_OF_DRAGONKIND;
const GOGGLES: &str = names::PYROMANCERS_GOGGLES;
const COURTYARD: &str = names::SECLUDED_COURTYARD;
const WHELP: &str = names::FURNACE_WHELP;
const BOLT: &str = names::LIGHTNING_BOLT;

/// "If that mana is spent on a Dragon creature spell, it gains haste until end of turn."
const GIVES_HASTE: &[Scenario] = &[
    Scenario::new("A Dragon creature spell paid for with the Orb's mana attacks at once")
        .interaction(&[WHELP])
        .battlefield(
            P0,
            &[ORB, names::MOUNTAIN, names::MOUNTAIN, names::MOUNTAIN],
        )
        .hand(P0, &[WHELP])
        .actions(&[
            ME.casts(WHELP),
            Resolve,
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.attacks_with(WHELP),
            advance_to(1, TurnStep::PostcombatMain),
            THEM.life(18),
        ]),
    Scenario::new("The Orb's mana gives a creature spell that is no Dragon nothing")
        .interaction(&[names::KIRD_APE, names::SILVER_MYR])
        .battlefield(P0, &[ORB, names::SILVER_MYR])
        .hand(P0, &[names::KIRD_APE])
        .actions(&[
            ME.casts(names::KIRD_APE),
            Resolve,
            ME.controls(names::KIRD_APE, 1),
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            // The Myr, or no attack: the Ape came under its controller's control this turn.
            ME.deciding(DecisionKind::Attacker, 2),
        ]),
];

/// "When that mana is spent to cast a red instant or sorcery spell, copy that spell and you may
/// choose new targets for the copy." The ability triggers as the mana is spent, so it goes on the
/// stack above the spell, and it copies the spell though it was countered.
const COPIES_THE_SPELL: &[Scenario] = &[
    Scenario::new("The Goggles' mana copies the red instant it pays for")
        .interaction(&[BOLT, names::KIRD_APE])
        .battlefield(P0, &[GOGGLES])
        .battlefield(P1, &[names::KIRD_APE])
        .hand(P0, &[BOLT])
        .actions(&[
            ME.casts(BOLT),
            ME.targets_player(THEM),
            stack(2),
            Resolve,
            ME.targets(names::KIRD_APE),
            stack(2),
            Resolve,
            THEM.has(Zone::Graveyard, names::KIRD_APE, 1),
            THEM.life(20),
            Resolve,
            THEM.life(17),
        ]),
    Scenario::new("The Goggles' mana copies a spell that was countered")
        .interaction(&[BOLT])
        .battlefield(P0, &[GOGGLES])
        .battlefield(P1, &[names::ISLAND, names::ISLAND])
        .hand(P0, &[BOLT])
        .hand(P1, &[names::COUNTERSPELL])
        .actions(&[
            ME.casts(BOLT),
            ME.targets_player(THEM),
            THEM.casts(names::COUNTERSPELL),
            Resolve,
            ME.has(Zone::Graveyard, BOLT, 1),
            Resolve,
            ME.targets_player(THEM),
            Resolve,
            THEM.life(17),
        ]),
    Scenario::new("The Goggles' mana spent on a blue sorcery copies nothing")
        .interaction(&[names::DIVINATION])
        .battlefield(P0, &[GOGGLES, names::ISLAND, names::ISLAND])
        .hand(P0, &[names::DIVINATION])
        .library(P0, &[names::ISLAND; 4])
        .actions(&[
            ME.casts(names::DIVINATION),
            stack(1),
            Resolve,
            ME.has_cards(Zone::Hand, 2),
        ]),
];

/// "Spend this mana only to cast a creature spell of the chosen type or activate an ability of a
/// creature source of the chosen type."
const PAYS_FOR_ABILITIES_OF_THE_TYPE: &[Scenario] = &[
    Scenario::new("The Courtyard's mana activates an ability of a creature of the chosen type")
        .interaction(&[names::SHIVAN_DRAGON])
        .battlefield(P0, &[names::SHIVAN_DRAGON])
        .hand(P0, &[COURTYARD])
        .actions(&[
            ME.plays(COURTYARD),
            ME.chooses_named("Dragon"),
            ME.activates(names::SHIVAN_DRAGON, 0),
            Resolve,
            ME.tapped(COURTYARD, 1),
            ME.pt(names::SHIVAN_DRAGON, 6, 5),
        ]),
    Scenario::new("The Courtyard's mana activates no ability of a creature of another type")
        .interaction(&[names::SHIVAN_DRAGON, names::LLANOWAR_ELVES])
        .battlefield(P0, &[names::SHIVAN_DRAGON])
        .hand(P0, &[COURTYARD, names::LLANOWAR_ELVES])
        .actions(&[
            ME.plays(COURTYARD),
            ME.chooses_named("Elf"),
            ME.can_activate(names::SHIVAN_DRAGON, false),
            ME.casts(names::LLANOWAR_ELVES),
            Resolve,
            ME.controls(names::LLANOWAR_ELVES, 1),
        ]),
];

pub(crate) static BY_CARD: &[(&str, &[Scenario])] = &[
    (ORB, GIVES_HASTE),
    (GOGGLES, COPIES_THE_SPELL),
    (COURTYARD, PAYS_FOR_ABILITIES_OF_THE_TYPE),
];
