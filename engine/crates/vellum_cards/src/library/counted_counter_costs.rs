//! Costs that remove as many counters from their own permanent as its controller says, or all of
//! them ([CR 107.3a], [CR 107.1c]): at priority, as part of paying for a spell, and as a loyalty
//! ability's "−X".
//!
//! [CR 107.3a]: https://yawgatog.com/resources/magic-rules/#R1073a
//! [CR 107.1c]: https://yawgatog.com/resources/magic-rules/#R1071c

use vellum_card::{ManaColor, Subtype};
use vellum_engine::state::CounterKind;
use vellum_engine::{DecisionKind, Zone};
use vellum_scenario::{P0, P1, Permanent, Scenario};
use vellum_scenario_types::{ME, Resolve, THEM};

use crate::{names, props};

const FOUNTAIN: &str = names::FOUNTAIN_OF_CHO;
const STORAGE: CounterKind = CounterKind::Storage;
/// {W}{W}.
const KNIGHT: &str = names::WHITE_KNIGHT;

/// Fountain of Cho untapped with `n` storage counters.
const fn fountain(n: u8) -> Permanent {
    Permanent::new(FOUNTAIN).counters(STORAGE, n)
}

/// "Remove any number of storage counters": the player says how many at priority, and a payment
/// removes no more than it needs.
pub const ANY_NUMBER: &[Scenario] = &[
    Scenario::new("A storage land adds one mana for each counter its controller removes")
        .interaction(&[KNIGHT])
        .permanents(P0, &[fountain(3)])
        .hand(P0, &[KNIGHT])
        .actions(&[
            ME.activates(FOUNTAIN, 2),
            // None, one, two or all three.
            ME.deciding(DecisionKind::X, 4),
            ME.x(2),
            ME.mana(ManaColor::White, 2),
            ME.counters(FOUNTAIN, STORAGE, 1),
            ME.tapped(FOUNTAIN, 1),
            ME.casts(KNIGHT),
            Resolve,
            ME.controls(KNIGHT, 1),
        ]),
    Scenario::new("Paying from a storage land removes only the counters the cost needs")
        .interaction(&[KNIGHT])
        .permanents(P0, &[fountain(5)])
        .hand(P0, &[KNIGHT])
        .actions(&[
            ME.casts(KNIGHT),
            ME.mana(ManaColor::White, 0),
            ME.counters(FOUNTAIN, STORAGE, 3),
            Resolve,
            ME.controls(KNIGHT, 1),
        ]),
    Scenario::new("Lands pay before the counters of a storage land do")
        .interaction(&[KNIGHT])
        .battlefield(P0, &[names::PLAINS])
        .permanents(P0, &[fountain(5)])
        .hand(P0, &[KNIGHT])
        .actions(&[
            ME.casts(KNIGHT),
            ME.tapped(names::PLAINS, 1),
            ME.counters(FOUNTAIN, STORAGE, 4),
            Resolve,
            ME.controls(KNIGHT, 1),
        ]),
    Scenario::new("A storage land with too few counters pays for no spell")
        .interaction(&[KNIGHT])
        .permanents(P0, &[fountain(1)])
        .hand(P0, &[KNIGHT])
        .actions(&[
            ME.activates(FOUNTAIN, 2),
            ME.x(1),
            ME.mana(ManaColor::White, 1),
            ME.has(Zone::Hand, KNIGHT, 1),
        ]),
];

const BATTERY: &str = names::BLACK_MANA_BATTERY;

/// "Add {B}, then add an additional {B} for each charge counter removed this way" makes mana for
/// no counter too.
pub const NONE_REMOVED: &[Scenario] =
    &[
        Scenario::new("A mana battery with no counters taps for one mana")
            .battlefield(P0, &[BATTERY])
            .actions(&[
                ME.activates(BATTERY, 1),
                ME.mana(ManaColor::Black, 1),
                ME.tapped(BATTERY, 1),
            ]),
    ];

const SLAGHEAP: &str = names::MOLTEN_SLAGHEAP;

/// "{1}, Remove X storage counters from this land": an ability without {T}, whose {1} the land's
/// own "{T}: Add {C}" pays.
pub const X_FOR_A_PRICE: &[Scenario] =
    &[
        Scenario::new("A storage land taps for the {1} of its own ability in one payment")
            .interaction(&[names::TERMINATE])
            .permanents(P0, &[Permanent::new(SLAGHEAP).counters(STORAGE, 4)])
            .hand(P0, &[names::TERMINATE])
            .battlefield(P1, &[props::VANILLA.card])
            .actions(&[
                ME.casts(names::TERMINATE),
                ME.tapped(SLAGHEAP, 1),
                ME.counters(SLAGHEAP, STORAGE, 2),
                Resolve,
                THEM.has(Zone::Graveyard, props::VANILLA.card, 1),
            ]),
    ];

const SORIN: &str = names::SORIN_VENGEFUL_BLOODLORD;
/// Creature cards of mana value 0, 2 and 5.
const FREE: &str = props::COLORLESS_CREATURE.card;
const CHEAP: &str = props::GREEN_CREATURE.card;
const DEAR: &str = names::SERRA_ANGEL;
const X_DROP: &str = names::HANGARBACK_WALKER;
const HELIX: &str = names::LIGHTNING_HELIX;

/// "−X": X is announced as the ability is activated, before its target "with mana value X", and
/// is at most the loyalty there.
pub const LOYALTY_X: &[Scenario] =
    &[
        Scenario::new("A loyalty ability that costs X takes the loyalty its controller announces")
            .interaction(&[DEAR])
            .battlefield(P0, &[SORIN])
            .graveyard(P0, &[FREE, CHEAP, DEAR])
            .actions(&[
                ME.activates(SORIN, 2),
                // 0 or 2: no creature card has the mana values between, and 5 is above his loyalty
                // of 4.
                ME.deciding(DecisionKind::X, 2),
                ME.x(2),
                ME.has_loyalty(SORIN, 2),
                Resolve,
                ME.controls(CHEAP, 1),
                ME.has_subtype(CHEAP, Subtype::Vampire, true),
                ME.has(Zone::Graveyard, FREE, 1),
            ]),
    ];

/// X is 0 for a card whose mana cost has {X}, anywhere but on the stack (see CR 202.3e).
pub const X_IN_A_GRAVEYARD: &[Scenario] =
    &[
        Scenario::new("A creature card with {X} in its mana cost has mana value 0 in a graveyard")
            .interaction(&[X_DROP])
            .battlefield(P0, &[SORIN])
            .graveyard(P0, &[X_DROP])
            .actions(&[
                // 0 is the only X, so it is not asked for, and the 0/0 dies at once.
                ME.activates(SORIN, 2),
                ME.has_loyalty(SORIN, 4),
                Resolve,
                ME.has(Zone::Graveyard, X_DROP, 1),
            ]),
    ];

/// Sorin's first ability uses his last known information once he is gone ([CR 608.2h]): "the
/// effect uses the object's last known information."
///
/// [CR 608.2h]: https://yawgatog.com/resources/magic-rules/#R6082h
pub const DEPARTED_LIFELINK: &[Scenario] =
    &[
        Scenario::new("Sorin's damage gains life after he leaves the battlefield")
            .interaction(&[HELIX])
            .permanents(
                P0,
                &[Permanent::new(SORIN).counters(CounterKind::Loyalty, 1)],
            )
            .battlefield(P1, &[names::MOUNTAIN, names::PLAINS])
            .hand(P1, &[HELIX])
            .actions(&[
                ME.activates(SORIN, 1),
                ME.targets_player(THEM),
                THEM.casts(HELIX),
                THEM.targets(SORIN),
                // Lightning Helix, and then Sorin's ability with nothing left to answer it.
                Resolve,
                ME.has(Zone::Graveyard, SORIN, 1),
                THEM.life(22),
                ME.life(21),
            ]),
    ];

pub(crate) static BY_CARD: &[(&str, &[Scenario])] = &[
    (FOUNTAIN, ANY_NUMBER),
    (SLAGHEAP, X_FOR_A_PRICE),
    (BATTERY, NONE_REMOVED),
    (SORIN, LOYALTY_X),
    (SORIN, X_IN_A_GRAVEYARD),
    (SORIN, DEPARTED_LIFELINK),
];
