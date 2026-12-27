//! "All lands lose all abilities except mana abilities." (Blood Sun) and "Players can't activate
//! planeswalkers' loyalty abilities." (The Immortal Sun).

use vellum_card::{Castings, FaceIx};
use vellum_engine::card::{ManaColor, Subtype};
use vellum_engine::state::CounterKind;
use vellum_engine::{DecisionKind, TurnStep, Zone};
use vellum_scenario::{Action, Assertion, P0, P1, Permanent, Scenario};
use vellum_scenario_types::{ME, Resolve, THEM, advance_to, stack};

use crate::{names, props};

const BLOOD: &str = names::BLOOD_SUN;
const IMMORTAL: &str = names::THE_IMMORTAL_SUN;
const DISENCHANT: &str = names::DISENCHANT;
const TEMPLE: &str = names::TEMPLE_OF_MALICE;
const WILDS: &str = names::EVOLVING_WILDS;
const URBORG: &str = names::URBORG_TOMB_OF_YAWGMOTH;
const TREE: &str = names::THE_WORLD_TREE;
const NEST: &str = names::SQUIRREL_NEST;
const CAVERN: &str = names::ZOETIC_CAVERN;
const SAGA: &str = names::URZAS_SAGA;
const ASHAYA: &str = names::ASHAYA_SOUL_OF_THE_WILD;
/// Ashaya is a land too. The ability that sets its power and toughness goes, so it would die as a
/// 0/0 without a counter.
const LASTING_ASHAYA: Permanent = Permanent::new(ASHAYA).counters(CounterKind::PlusOne, 1);
const CAULDRON: &str = names::AGATHAS_SOUL_CAULDRON;
const PINGER: &str = names::PRODIGAL_SORCERER;
const ELVES: &str = names::LLANOWAR_ELVES;
const BIRDS: &str = names::BIRDS_OF_PARADISE;
const UNSUMMON: &str = names::UNSUMMON;
const PARROT: &str = names::PORCUPARROT;
const LUXIOR: &str = names::LUXIOR_GIADAS_GIFT;
const GNOME: &str = names::MARKET_GNOME;
const PLAINS: &str = names::PLAINS;
const ISLAND: &str = names::ISLAND;
const FOREST: &str = names::FOREST;
const SWAMP: &str = names::SWAMP;
const MOUNTAIN: &str = names::MOUNTAIN;
const EQUIPMENT: &str = props::EQUIPMENT.card;
const WALKER: &str = props::PLANESWALKER.card;
const SQUIRREL: &str = "Squirrel Token";

/// A land that would enter tapped loses that ability before it applies ([CR 614.12]): "check the
/// characteristics of the permanent as it would exist on the battlefield". It has lost its other
/// abilities by the time they would trigger. A Saga's lore counter comes from an ability it has
/// too (see [CR 715.3a]).
///
/// [CR 614.12]: https://yawgatog.com/resources/magic-rules/#R61412
/// [CR 715.3a]: https://yawgatog.com/resources/magic-rules/#R7153a
const ENTERING: &[Scenario] = &[
    Scenario::new("a land that enters tapped enters untapped under Blood Sun and doesn't trigger")
        .interaction(&[TEMPLE])
        .battlefield(P0, &[BLOOD])
        .hand(P0, &[TEMPLE])
        .library(P0, &[ISLAND, ISLAND])
        .actions(&[
            ME.plays(TEMPLE),
            ME.tapped(TEMPLE, 0),
            stack(0),
            ME.controls(TEMPLE, 1),
        ]),
    Scenario::new("a Saga land enters with no lore counter under Blood Sun")
        .interaction(&[SAGA])
        .battlefield(P0, &[BLOOD])
        .hand(P0, &[SAGA])
        .actions(&[
            ME.plays(SAGA),
            ME.counters(SAGA, CounterKind::Lore, 0),
            stack(0),
            ME.controls(SAGA, 1),
        ]),
];

/// Only mana abilities stay, those that a basic land type gives among them, and an ability is one
/// only if it could add mana ([CR 605.1a]): "it could add mana to a player’s mana pool when it
/// resolves". An effect in an earlier layer still applies ([CR 613.6]).
///
/// [CR 605.1a]: https://yawgatog.com/resources/magic-rules/#R6051a
/// [CR 613.6]: https://yawgatog.com/resources/magic-rules/#R6136
const ACTIVATING: &[Scenario] = &[
    Scenario::new("a land can't search under Blood Sun until Blood Sun is gone")
        .interaction(&[WILDS, DISENCHANT])
        .battlefield(P0, &[BLOOD, WILDS, PLAINS, PLAINS])
        .hand(P0, &[DISENCHANT])
        .actions(&[
            ME.can_activate(WILDS, false),
            ME.casts(DISENCHANT),
            Resolve,
            ME.can_activate(WILDS, true),
        ]),
    Scenario::new("an opponent's land can't search under Blood Sun")
        .interaction(&[WILDS])
        .at(2, P1, TurnStep::PrecombatMain)
        .battlefield(P0, &[BLOOD])
        .battlefield(P1, &[WILDS, EQUIPMENT, ISLAND, props::GREEN_CREATURE.card])
        .actions(&[THEM.can_activate(WILDS, false)]),
    Scenario::new("Urborg still makes an Island a Swamp under Blood Sun, and it taps for {B}")
        .interaction(&[URBORG, names::DARK_RITUAL])
        .battlefield(P0, &[BLOOD, URBORG])
        .permanents(P0, &[Permanent::new(ISLAND)])
        .hand(P0, &[names::DARK_RITUAL, names::DARK_RITUAL])
        .actions(&[
            ME.has_subtype(ISLAND, Subtype::Swamp, true),
            ME.casts(names::DARK_RITUAL),
            Resolve,
            ME.mana(ManaColor::Black, 3),
        ]),
    Scenario::new("an artifact land under Blood Sun loses indestructible and taps for {C}")
        .interaction(&[names::DARKSTEEL_CITADEL, DISENCHANT])
        .battlefield(P0, &[BLOOD, names::DARKSTEEL_CITADEL])
        .hand(P0, &[EQUIPMENT])
        .battlefield(P1, &[PLAINS, PLAINS])
        .hand(P1, &[DISENCHANT])
        .actions(&[
            ME.casts(EQUIPMENT),
            THEM.casts(DISENCHANT),
            THEM.targets(names::DARKSTEEL_CITADEL),
            Resolve,
            ME.has(Zone::Graveyard, names::DARKSTEEL_CITADEL, 1),
        ]),
    // A permanent can be turned face up only if it would have morph then (see CR 702.37e).
    Scenario::new("a face-down land with morph can't be turned face up under Blood Sun")
        .interaction(&[CAVERN])
        .battlefield(P0, &[BLOOD, ISLAND, ISLAND, EQUIPMENT])
        .permanents(P0, &[Permanent::new(CAVERN).face_down()])
        // To equip the face-down creature, or to pass.
        .actions(&[ME.deciding(DecisionKind::Priority, 2)]),
];

/// An ability that an effect gives a land after Blood Sun entered stays, and one given before
/// goes ([CR 613.7]): "An effect with an earlier timestamp is applied before an effect with a
/// later timestamp."
///
/// [CR 613.7]: https://yawgatog.com/resources/magic-rules/#R6137
const GRANTED: &[Scenario] = &[
    Scenario::new("a land keeps an ability it gained after Blood Sun entered")
        .interaction(&[NEST])
        .battlefield(P0, &[BLOOD, FOREST, FOREST, FOREST, ISLAND])
        .hand(P0, &[NEST])
        .actions(&[
            ME.casts(NEST),
            ME.targets(ISLAND),
            Resolve,
            ME.activates_granted(ISLAND, 0),
            Resolve,
            ME.controls(SQUIRREL, 1),
        ]),
    Scenario::new("a land loses an ability it gained before Blood Sun entered")
        .interaction(&[NEST])
        .battlefield(
            P0,
            &[FOREST, FOREST, FOREST, ISLAND, MOUNTAIN, MOUNTAIN, MOUNTAIN],
        )
        .hand(P0, &[NEST, BLOOD])
        .library(P0, &[PLAINS, PLAINS])
        .actions(&[
            ME.casts(NEST),
            ME.targets(ISLAND),
            Resolve,
            ME.can_activate(ISLAND, true),
            ME.casts(BLOOD),
            Resolve,
            Resolve,
            ME.has(Zone::Hand, PLAINS, 1),
            ME.can_activate(ISLAND, false),
        ]),
    // Whether the older land's effect exists depends on Blood Sun (see CR 613.8a).
    Scenario::new("a land that gives lands a mana ability gives none under Blood Sun")
        .interaction(&[TREE, names::DARK_RITUAL])
        .battlefield(P0, &[TREE, PLAINS, PLAINS, PLAINS, PLAINS, PLAINS, BLOOD])
        .hand(P0, &[names::DARK_RITUAL, EQUIPMENT])
        .actions(&[Action::assert(Assertion::CastAvailable {
            player: P0,
            zone: Zone::Hand,
            card: names::DARK_RITUAL,
            available: false,
        })]),
];

/// Ashaya makes creatures lands, so what they have from elsewhere goes too: the abilities of a
/// card under a merged permanent ([CR 702.140e]) and those that a lending effect gives. The mana
/// abilities among them stay.
///
/// [CR 702.140e]: https://yawgatog.com/resources/magic-rules/#R702140e
const CREATURES_THAT_ARE_LANDS: &[Scenario] = &[
    Scenario::new("a creature that is a land keeps only the mana abilities lent to it")
        .interaction(&[ASHAYA, CAULDRON, PINGER, BIRDS, UNSUMMON])
        .permanents(
            P0,
            &[
                LASTING_ASHAYA,
                Permanent::new(CAULDRON).exiled_with(&[PINGER, BIRDS]),
                Permanent::new(props::GREEN_CREATURE.card).counters(CounterKind::PlusOne, 1),
                Permanent::new(MOUNTAIN),
                Permanent::new(MOUNTAIN),
                Permanent::new(MOUNTAIN),
            ],
        )
        .hand(P0, &[BLOOD, UNSUMMON])
        .library(P0, &[PLAINS, PLAINS])
        .actions(&[
            ME.can_activate(props::GREEN_CREATURE.card, true),
            ME.casts(BLOOD),
            Resolve,
            Resolve,
            ME.can_activate(props::GREEN_CREATURE.card, false),
            // The only {U} is the lent one.
            ME.casts(UNSUMMON),
            ME.targets(ASHAYA),
            Resolve,
            ME.has(Zone::Hand, ASHAYA, 1),
        ]),
    Scenario::new("a merged creature that is a land keeps only mana abilities under Blood Sun")
        .interaction(&[ASHAYA, PARROT, BIRDS, UNSUMMON])
        .permanents(P0, &[LASTING_ASHAYA])
        .battlefield(P0, &[BLOOD, BIRDS, MOUNTAIN, MOUNTAIN, MOUNTAIN])
        .hand(P0, &[PARROT, UNSUMMON])
        .library(P0, &[PLAINS; 3])
        .library(P1, &[PLAINS; 3])
        .actions(&[
            Action::Cast {
                player: P0,
                card: PARROT,
                face: FaceIx::FRONT,
                costs: Castings::only(0),
            },
            ME.targets(BIRDS),
            Resolve,
            ME.yes(),
            // The merged permanent untaps.
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.passes(),
            ME.done_attacking(),
            advance_to(3, TurnStep::PrecombatMain),
            ME.can_activate(PARROT, false),
            ME.casts(UNSUMMON),
            ME.targets(ASHAYA),
            ME.tapped(PARROT, 1),
        ]),
    Scenario::new("a merged creature that is a land has no triggers under Blood Sun")
        .interaction(&[ASHAYA, names::GEMRAZER, GNOME, names::DOOM_BLADE])
        .permanents(
            P0,
            &[LASTING_ASHAYA.tapped(), Permanent::new(GNOME).tapped()],
        )
        .battlefield(P0, &[BLOOD, FOREST, FOREST, FOREST, SWAMP, SWAMP])
        .hand(P0, &[names::GEMRAZER, names::DOOM_BLADE])
        .library(P0, &[PLAINS, PLAINS])
        .actions(&[
            Action::Cast {
                player: P0,
                card: names::GEMRAZER,
                face: FaceIx::FRONT,
                costs: Castings::only(0),
            },
            ME.targets(GNOME),
            Resolve,
            ME.yes(),
            ME.controls(names::GEMRAZER, 1),
            stack(0),
            ME.casts(names::DOOM_BLADE),
            ME.targets(names::GEMRAZER),
            Resolve,
            // The order of the two cards in the graveyard.
            ME.picks(GNOME),
            ME.has(Zone::Graveyard, GNOME, 1),
            stack(0),
            ME.life(20),
        ]),
    Scenario::new("a creature that is a land loses \"exile it instead\" to a later Blood Sun")
        .interaction(&[ASHAYA, ELVES, names::CANT_STAY_AWAY, names::LIGHTNING_BOLT])
        .permanents(P0, &[LASTING_ASHAYA])
        .battlefield(P0, &[PLAINS, SWAMP, MOUNTAIN, MOUNTAIN, MOUNTAIN, MOUNTAIN])
        .graveyard(P0, &[ELVES])
        .hand(P0, &[names::CANT_STAY_AWAY, BLOOD, names::LIGHTNING_BOLT])
        .library(P0, &[PLAINS, PLAINS])
        .actions(&[
            ME.casts(names::CANT_STAY_AWAY),
            Resolve,
            ME.casts(BLOOD),
            Resolve,
            Resolve,
            ME.casts(names::LIGHTNING_BOLT),
            ME.targets(ELVES),
            Resolve,
            ME.has(Zone::Graveyard, ELVES, 1),
        ]),
];

/// The rule stops both players, for as long as The Immortal Sun is there. It stops the loyalty
/// abilities of planeswalkers: a permanent that isn't one can have such an ability
/// ([CR 606.2]): "An activated ability with a loyalty symbol in its cost is a loyalty ability."
///
/// [CR 606.2]: https://yawgatog.com/resources/magic-rules/#R6062
const NO_LOYALTY: &[Scenario] = &[
    Scenario::new("a planeswalker's abilities can't be activated until The Immortal Sun is gone")
        .interaction(&[DISENCHANT])
        .battlefield(P0, &[IMMORTAL, WALKER, PLAINS, PLAINS])
        .hand(P0, &[DISENCHANT])
        .actions(&[
            ME.can_activate(WALKER, false),
            ME.casts(DISENCHANT),
            Resolve,
            ME.can_activate(WALKER, true),
        ]),
    Scenario::new("an opponent's planeswalker can't be activated and their Equipment can")
        .at(2, P1, TurnStep::PrecombatMain)
        .battlefield(P0, &[IMMORTAL])
        .battlefield(
            P1,
            &[
                WALKER,
                EQUIPMENT,
                props::GREEN_CREATURE.card,
                FOREST,
                FOREST,
                FOREST,
            ],
        )
        .actions(&[
            THEM.can_activate(WALKER, false),
            THEM.can_activate(EQUIPMENT, true),
        ]),
    Scenario::new("The Immortal Sun lets a creature that is no planeswalker use loyalty abilities")
        .interaction(&[LUXIOR])
        .battlefield(P0, &[IMMORTAL, LUXIOR, WALKER, ISLAND])
        .actions(&[
            ME.can_activate(WALKER, false),
            ME.activates(LUXIOR, 2),
            Resolve,
            ME.creature(WALKER, true),
            ME.can_activate(WALKER, true),
        ]),
];

/// This module's scenarios by the card that has the effect, which the oracles play as
/// that card's ([`crate::library::by_card`]).
pub(crate) static BY_CARD: &[(&str, &[Scenario])] = &[
    (BLOOD, ENTERING),
    (BLOOD, ACTIVATING),
    (BLOOD, GRANTED),
    (BLOOD, CREATURES_THAT_ARE_LANDS),
    (IMMORTAL, NO_LOYALTY),
];
