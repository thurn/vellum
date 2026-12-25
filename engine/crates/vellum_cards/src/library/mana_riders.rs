//! Mana that does something to the spell it is spent on ([CR 106.6]): "Some spells or abilities
//! that produce mana restrict how that mana can be spent, have an additional effect that affects
//! the spell or ability that mana is spent on, or create a delayed triggered ability (see rule
//! 603.7a) that triggers when that mana is spent." And mana that pays for the abilities of
//! sources of a chosen type.
//!
//! [CR 106.6]: https://yawgatog.com/resources/magic-rules/#R1066

use vellum_engine::card::{Castings, FaceIx};
use vellum_engine::state::CounterKind;
use vellum_engine::{DecisionKind, TurnStep, Zone};
use vellum_scenario::prelude::Action;
use vellum_scenario::{P0, P1, Permanent, Scenario};
use vellum_scenario_types::{ME, Resolve, THEM, advance_to, stack};

use crate::names;

const ORB: &str = names::CARNELIAN_ORB_OF_DRAGONKIND;
const GOGGLES: &str = names::PYROMANCERS_GOGGLES;
const COURTYARD: &str = names::SECLUDED_COURTYARD;
const WELL: &str = names::THE_EVERFLOWING_WELL;
const SMITHY: &str = names::THOUSAND_MOONS_SMITHY;
const BARRACKS: &str = "Barracks of the Thousand";
const GRINDER: &str = names::BRASSS_TUNNEL_GRINDER;
const TECUTLAN: &str = "Tecutlan, the Searing Rift";
const LANTERN: &str = names::CHROMATIC_LANTERN;
const LIONS: &str = names::SAVANNAH_LIONS;
const GNOME: &str = "Gnome Soldier Token";
const APE: &str = names::KIRD_APE;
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

/// "Whenever you cast a permanent spell using mana produced by The Myriad Pools, up to one other
/// target permanent you control becomes a copy of that spell until end of turn." The ability is
/// above the spell on the stack, so the permanent is a copy before the spell resolves.
const BECOMES_A_COPY_OF_THE_SPELL: &[Scenario] = &[
    Scenario::new("A permanent becomes a copy of the spell the Pools' mana casts for a turn")
        .interaction(&[names::HEDRON_CRAB, APE])
        .permanents(P0, &[Permanent::new(WELL).transformed()])
        .battlefield(P0, &[APE])
        .hand(P0, &[names::HEDRON_CRAB])
        .actions(&[
            ME.casts(names::HEDRON_CRAB),
            ME.target_count(1),
            stack(2),
            Resolve,
            stack(1),
            ME.controls(APE, 0),
            ME.pt(names::HEDRON_CRAB, 0, 2),
            Resolve,
            ME.controls(names::HEDRON_CRAB, 2),
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.done_attacking(),
            advance_to(2, TurnStep::Upkeep),
            ME.controls(names::HEDRON_CRAB, 1),
            ME.controls(APE, 1),
        ]),
    Scenario::new("A permanent becomes a copy of the Pools' spell though it was countered")
        .interaction(&[names::HEDRON_CRAB, APE])
        .permanents(P0, &[Permanent::new(WELL).transformed()])
        .battlefield(P0, &[APE])
        .hand(P0, &[names::HEDRON_CRAB])
        .battlefield(P1, &[names::ISLAND, names::ISLAND])
        .hand(P1, &[names::COUNTERSPELL])
        .actions(&[
            ME.casts(names::HEDRON_CRAB),
            ME.target_count(1),
            THEM.casts(names::COUNTERSPELL),
            Resolve,
            ME.has(Zone::Graveyard, names::HEDRON_CRAB, 1),
            ME.controls(APE, 0),
            ME.controls(names::HEDRON_CRAB, 1),
        ]),
    Scenario::new("The Pools' mana spent on a sorcery has nothing become a copy")
        .interaction(&[names::DIVINATION, APE])
        .permanents(P0, &[Permanent::new(WELL).transformed()])
        .battlefield(P0, &[APE, names::ISLAND, names::ISLAND])
        .hand(P0, &[names::DIVINATION])
        .library(P0, &[names::ISLAND; 4])
        .actions(&[
            ME.casts(names::DIVINATION),
            stack(1),
            Resolve,
            ME.has_cards(Zone::Hand, 2),
            ME.controls(APE, 1),
        ]),
    // Any mana the land made is mana it produced, with whichever ability.
    Scenario::new("The Pools' mana from the Lantern's ability has a permanent become a copy")
        .interaction(&[LANTERN, LIONS, APE])
        .permanents(
            P0,
            &[
                Permanent::new(WELL).transformed(),
                Permanent::new(LANTERN).tapped(),
            ],
        )
        .battlefield(P0, &[APE])
        .hand(P0, &[LIONS])
        .actions(&[
            ME.casts(LIONS),
            ME.target_count(1),
            ME.targets(APE),
            stack(2),
            Resolve,
            ME.controls(APE, 0),
            ME.controls(LIONS, 1),
        ]),
    // The copy has the characteristics of the spell and not the counters it enters with.
    Scenario::new("A copy of the Pools' spell has none of the counters X gives the spell")
        .interaction(&[names::ENDLESS_ONE, APE])
        .permanents(P0, &[Permanent::new(WELL).transformed()])
        .battlefield(P0, &[APE, names::ISLAND])
        .hand(P0, &[names::ENDLESS_ONE])
        .actions(&[
            ME.casts(names::ENDLESS_ONE),
            ME.x(2),
            ME.target_count(1),
            ME.targets(APE),
            Resolve,
            ME.has(Zone::Graveyard, APE, 1),
            Resolve,
            ME.pt(names::ENDLESS_ONE, 2, 2),
        ]),
    // An Aura attached to nothing is put into its owner's graveyard (see CR 704.5m).
    Scenario::new(
        "A permanent that becomes a copy of the Pools' Aura spell is put into a graveyard",
    )
    .interaction(&[names::ABOSHANS_DESIRE, APE, names::HEDRON_CRAB])
    .permanents(P0, &[Permanent::new(WELL).transformed()])
    .battlefield(P0, &[APE, names::HEDRON_CRAB])
    .hand(P0, &[names::ABOSHANS_DESIRE])
    .actions(&[
        ME.casts(names::ABOSHANS_DESIRE),
        ME.targets(names::HEDRON_CRAB),
        ME.target_count(1),
        ME.targets(APE),
        Resolve,
        ME.has(Zone::Graveyard, APE, 1),
        Resolve,
        ME.controls(names::ABOSHANS_DESIRE, 1),
    ]),
    // A planeswalker with loyalty 0 is put into its owner's graveyard (see CR 704.5i).
    Scenario::new(
        "A permanent that becomes a copy of the Pools' planeswalker spell has no loyalty",
    )
    .interaction(&[names::JACE_BELEREN, APE])
    .permanents(P0, &[Permanent::new(WELL).transformed()])
    .battlefield(P0, &[APE, names::ISLAND, names::ISLAND])
    .hand(P0, &[names::JACE_BELEREN])
    .actions(&[
        ME.casts(names::JACE_BELEREN),
        ME.target_count(1),
        ME.targets(APE),
        Resolve,
        ME.has(Zone::Graveyard, APE, 1),
        Resolve,
        ME.has_loyalty(names::JACE_BELEREN, 3),
    ]),
];

/// "Whenever you cast an artifact or creature spell using mana produced by Barracks of the
/// Thousand, create a white Gnome Soldier artifact creature token": one for each such spell,
/// before it resolves. The token counts itself and the Barracks, an artifact land.
const MAKES_A_GNOME: &[Scenario] = &[
    Scenario::new("The Barracks' mana spent on a creature spell makes a Gnome Soldier")
        .interaction(&[names::SAVANNAH_LIONS])
        .permanents(P0, &[Permanent::new(SMITHY).transformed()])
        .hand(P0, &[names::SAVANNAH_LIONS])
        .actions(&[
            ME.casts(names::SAVANNAH_LIONS),
            stack(2),
            Resolve,
            ME.controls(GNOME, 1),
            ME.token_pt(GNOME, 2, 2),
            Resolve,
            ME.token_pt(GNOME, 3, 3),
        ]),
    // Any mana the land made is mana it produced, with whichever ability.
    Scenario::new("The Barracks' mana from the Lantern's ability makes a Gnome Soldier")
        .interaction(&[LANTERN, APE])
        .permanents(
            P0,
            &[
                Permanent::new(SMITHY).transformed(),
                Permanent::new(LANTERN).tapped(),
            ],
        )
        .hand(P0, &[APE])
        .actions(&[
            ME.casts(APE),
            stack(2),
            Resolve,
            ME.controls(GNOME, 1),
            stack(1),
        ]),
    Scenario::new("The Barracks' black mana under Urborg makes a Gnome Soldier")
        .interaction(&[names::URBORG_TOMB_OF_YAWGMOTH, names::CARNOPHAGE])
        .permanents(
            P0,
            &[
                Permanent::new(SMITHY).transformed(),
                Permanent::new(names::URBORG_TOMB_OF_YAWGMOTH).tapped(),
            ],
        )
        .hand(P0, &[names::CARNOPHAGE])
        .actions(&[
            ME.casts(names::CARNOPHAGE),
            stack(2),
            Resolve,
            ME.controls(GNOME, 1),
            stack(1),
        ]),
    Scenario::new("The Barracks' mana spent on an enchantment spell makes nothing")
        .interaction(&[names::LAND_TAX])
        .permanents(P0, &[Permanent::new(SMITHY).transformed()])
        .hand(P0, &[names::LAND_TAX])
        .actions(&[
            ME.casts(names::LAND_TAX),
            ME.tapped(BARRACKS, 1),
            ME.controls(names::LAND_TAX, 1),
            ME.controls(GNOME, 0),
        ]),
    // The spell becomes cast after all its costs are paid (see CR 601.2i), so the Barracks is gone.
    Scenario::new("The Barracks sacrificed to bargain the spell its mana casts makes nothing")
        .interaction(&[names::HAMLET_GLUTTON])
        .permanents(P0, &[Permanent::new(SMITHY).transformed()])
        .battlefield(P0, &[names::FOREST; 4])
        .hand(P0, &[names::HAMLET_GLUTTON])
        .actions(&[
            Action::Cast {
                player: P0,
                card: names::HAMLET_GLUTTON,
                face: FaceIx::FRONT,
                costs: Castings::only(0),
            },
            ME.has(Zone::Graveyard, SMITHY, 1),
            ME.controls(names::HAMLET_GLUTTON, 1),
            ME.controls(GNOME, 0),
        ]),
    Scenario::new("Five artifacts and creatures tapped turn the Smithy into the Barracks")
        .interaction(&[names::DARKSTEEL_RELIC])
        .battlefield(
            P0,
            &[
                SMITHY,
                names::DARKSTEEL_RELIC,
                names::DARKSTEEL_RELIC,
                names::DARKSTEEL_RELIC,
                names::DARKSTEEL_RELIC,
                names::DARKSTEEL_RELIC,
            ],
        )
        .library(P0, &[names::ISLAND; 2])
        .library(P1, &[names::ISLAND; 2])
        .actions(&[
            advance_to(3, TurnStep::PrecombatMain),
            Resolve,
            ME.picks_up_to(SMITHY),
            ME.tapped(names::DARKSTEEL_RELIC, 4),
            ME.tapped(BARRACKS, 1),
        ]),
    // Both {W} are mana the Barracks produced, and the spell is cast once.
    Scenario::new("Two mana from the Barracks spent on one spell make one Gnome Soldier")
        .interaction(&[names::MANA_REFLECTION, names::WHITE_KNIGHT])
        .permanents(P0, &[Permanent::new(SMITHY).transformed()])
        .battlefield(P0, &[names::MANA_REFLECTION])
        .hand(P0, &[names::WHITE_KNIGHT])
        .actions(&[
            ME.casts(names::WHITE_KNIGHT),
            stack(2),
            Resolve,
            ME.controls(GNOME, 1),
        ]),
];

/// "Whenever you cast a permanent spell using mana produced by Tecutlan, discover X, where X is
/// that spell's mana value." The ability is above the spell on the stack, so it resolves first, and
/// it reads the spell's mana value though it was countered.
const DISCOVERS_ITS_MANA_VALUE: &[Scenario] = &[
    Scenario::new("Tecutlan's mana spent on a creature spell discovers its mana value")
        .interaction(&[APE, WHELP, LIONS])
        .permanents(P0, &[Permanent::new(GRINDER).transformed()])
        .hand(P0, &[APE])
        .library(P0, &[WHELP, names::ISLAND, LIONS, names::PLAINS])
        .actions(&[
            ME.casts(APE),
            stack(2),
            Resolve,
            ME.chooses(DecisionKind::CastOffer, LIONS),
            stack(2),
            Resolve,
            ME.controls(LIONS, 1),
            ME.controls(APE, 0),
            Resolve,
            ME.controls(APE, 1),
        ]),
    Scenario::new("Tecutlan discovers the mana value of a spell that was countered")
        .interaction(&[APE, LIONS])
        .permanents(P0, &[Permanent::new(GRINDER).transformed()])
        .hand(P0, &[APE])
        .library(P0, &[LIONS, names::PLAINS])
        .battlefield(P1, &[names::ISLAND, names::ISLAND])
        .hand(P1, &[names::COUNTERSPELL])
        .actions(&[
            ME.casts(APE),
            THEM.casts(names::COUNTERSPELL),
            Resolve,
            ME.has(Zone::Graveyard, APE, 1),
            Resolve,
            ME.chooses(DecisionKind::CastOffer, LIONS),
            Resolve,
            ME.controls(LIONS, 1),
        ]),
    // "If a permanent spell cast using mana produced by Tecutlan, the Searing Rift has {X} in its
    // mana cost, use the value chosen for X when calculating that spell's mana value."
    Scenario::new("Tecutlan counts the X of the spell its mana casts")
        .interaction(&[names::ENDLESS_ONE, names::HILL_GIANT])
        .permanents(P0, &[Permanent::new(GRINDER).transformed()])
        .battlefield(P0, &[names::ISLAND])
        .hand(P0, &[names::ENDLESS_ONE])
        .library(
            P0,
            &[names::HILL_GIANT, names::GRIZZLY_BEARS, names::PLAINS],
        )
        .actions(&[
            ME.casts(names::ENDLESS_ONE),
            ME.x(2),
            stack(2),
            Resolve,
            ME.chooses(DecisionKind::CastOffer, names::GRIZZLY_BEARS),
            Resolve,
            ME.controls(names::GRIZZLY_BEARS, 1),
            Resolve,
            ME.pt(names::ENDLESS_ONE, 2, 2),
        ]),
    Scenario::new("Tecutlan's mana spent on an instant discovers nothing")
        .interaction(&[BOLT, LIONS])
        .permanents(P0, &[Permanent::new(GRINDER).transformed()])
        .hand(P0, &[BOLT])
        .library(P0, &[LIONS])
        .actions(&[
            ME.casts(BOLT),
            ME.targets_player(THEM),
            ME.tapped(TECUTLAN, 1),
            THEM.life(17),
            ME.has(Zone::Library, LIONS, 1),
        ]),
    // Both {R} are mana Tecutlan produced, and the spell is cast once (see CR 603.2c).
    Scenario::new("Two mana from Tecutlan spent on one spell discover once")
        .interaction(&[names::MANA_REFLECTION, names::WARREN_INSTIGATOR, APE])
        .permanents(P0, &[Permanent::new(GRINDER).transformed()])
        .battlefield(P0, &[names::MANA_REFLECTION])
        .hand(P0, &[names::WARREN_INSTIGATOR])
        .library(P0, &[APE, names::PLAINS])
        .actions(&[ME.casts(names::WARREN_INSTIGATOR), stack(2)]),
    // "You choose how many cards to discard as the first ability of Brass's Tunnel-Grinder
    // resolves." A discarded land is a permanent card, so its owner descended.
    Scenario::new("The Tunnel-Grinder draws one more than it discards and bores as you descended")
        .interaction(&[BOLT])
        .battlefield(P0, &[names::MOUNTAIN; 3])
        .hand(P0, &[GRINDER, names::ISLAND, names::PLAINS])
        .library(P0, &[names::FOREST, names::FOREST, names::FOREST, BOLT])
        .actions(&[
            ME.casts(GRINDER),
            Resolve,
            Resolve,
            ME.picks_up_to(names::ISLAND),
            ME.done_picking(),
            ME.has(Zone::Graveyard, names::ISLAND, 1),
            ME.has(Zone::Hand, names::PLAINS, 1),
            ME.has(Zone::Hand, names::FOREST, 2),
            ME.counters(GRINDER, CounterKind::Bore, 0),
            advance_to(1, TurnStep::End),
            Resolve,
            ME.counters(GRINDER, CounterKind::Bore, 1),
        ]),
    Scenario::new("The third bore counter turns the Tunnel-Grinder into Tecutlan")
        .interaction(&[APE, BOLT])
        .permanents(
            P0,
            &[Permanent::new(GRINDER).counters(CounterKind::Bore, 2)],
        )
        .battlefield(P0, &[APE, names::MOUNTAIN])
        .hand(P0, &[BOLT])
        .actions(&[
            ME.casts(BOLT),
            ME.targets(APE),
            Resolve,
            ME.has(Zone::Graveyard, APE, 1),
            advance_to(1, TurnStep::End),
            Resolve,
            ME.controls(TECUTLAN, 1),
            ME.counters(TECUTLAN, CounterKind::Bore, 0),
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
    (WELL, BECOMES_A_COPY_OF_THE_SPELL),
    (SMITHY, MAKES_A_GNOME),
    (GRINDER, DISCOVERS_ITS_MANA_VALUE),
    (COURTYARD, PAYS_FOR_ABILITIES_OF_THE_TYPE),
];
