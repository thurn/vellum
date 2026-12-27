//! Casting from exile and the graveyard: suspend ([CR 702.62]), madness ([CR 702.35]),
//! plot ([CR 702.170]), foretell ([CR 702.143]), rebound ([CR 702.88]), granted retrace
//! ([CR 702.81]), aftermath ([CR 702.127]), and disturb ([CR 702.146]).
//!
//! [CR 702.62]: https://yawgatog.com/resources/magic-rules/#R70262
//! [CR 702.35]: https://yawgatog.com/resources/magic-rules/#R70235
//! [CR 702.170]: https://yawgatog.com/resources/magic-rules/#R702170
//! [CR 702.143]: https://yawgatog.com/resources/magic-rules/#R702143
//! [CR 702.88]: https://yawgatog.com/resources/magic-rules/#R70288
//! [CR 702.81]: https://yawgatog.com/resources/magic-rules/#R70281
//! [CR 702.127]: https://yawgatog.com/resources/magic-rules/#R702127
//! [CR 702.146]: https://yawgatog.com/resources/magic-rules/#R702146

use vellum_card::{Castings, FaceIx, TurnStep, Zone};
use vellum_engine::DecisionKind;
use vellum_scenario::{Action, Assertion, P0, P1, Scenario};
use vellum_scenario_types::{ME, Resolve, THEM, advance_to};

use crate::{names, props};

const BEAR: &str = props::VANILLA.card;
const BEARS: &str = names::GRIZZLY_BEARS;
const END: &str = names::LIVING_END;
const CHRONICLER: &str = names::AEON_CHRONICLER;
const TEMPER: &str = names::FIERY_TEMPER;
const THIRST: &str = names::THIRST_FOR_DISCOVERY;
const SHOW_OFF: &str = names::SLICKSHOT_SHOW_OFF;
const ONSLAUGHT: &str = names::KAYAS_ONSLAUGHT;
const EPHEMERATE: &str = names::EPHEMERATE;
const SIX: &str = names::SIX;
const CUT_RIBBONS: &str = names::CUT_RIBBONS;
const VETERAN: &str = names::LUNARCH_VETERAN;
const PHANTOM: &str = names::LUMINOUS_PHANTOM;

/// Suspend and release ([CR 702.62a](https://yawgatog.com/resources/magic-rules/#R70262a)):
/// Living End is exiled with three time counters, cast free when the last is removed on the
/// third upkeep, and ends in the graveyard after resolving.
pub const SUSPEND_SCENARIOS: &[Scenario] = &[Scenario::new(
    "Living End is suspended to exile, cast free on the third upkeep, and goes to graveyard",
)
.hand(P0, &[END])
.battlefield(
    P0,
    &[names::SWAMP, names::SWAMP, names::SWAMP, names::SWAMP, BEAR],
)
.battlefield(P1, &[BEAR])
.graveyard(P0, &[BEARS])
.graveyard(P1, &[BEARS])
.library(P0, &[names::ISLAND; 10])
.library(P1, &[names::ISLAND; 10])
.actions(&[
    ME.activates(END, 0),
    ME.has(Zone::Exile, END, 1),
    ME.done_attacking(),
    advance_to(2, TurnStep::PrecombatMain),
    THEM.passes(),
    THEM.done_attacking(),
    advance_to(3, TurnStep::Upkeep),
    Resolve,
    advance_to(3, TurnStep::PrecombatMain),
    ME.passes(),
    ME.done_attacking(),
    advance_to(4, TurnStep::PrecombatMain),
    THEM.passes(),
    THEM.done_attacking(),
    advance_to(5, TurnStep::Upkeep),
    Resolve,
    advance_to(5, TurnStep::PrecombatMain),
    ME.passes(),
    ME.done_attacking(),
    advance_to(6, TurnStep::PrecombatMain),
    THEM.passes(),
    THEM.done_attacking(),
    advance_to(7, TurnStep::Upkeep),
    Resolve,
    Resolve,
    ME.chooses(DecisionKind::CastOffer, END),
    Resolve,
    ME.controls(BEARS, 1),
    THEM.controls(BEARS, 1),
    ME.has(Zone::Graveyard, BEAR, 1),
    THEM.has(Zone::Graveyard, BEAR, 1),
    ME.has(Zone::Graveyard, END, 1),
    ME.has(Zone::Exile, END, 0),
])];

/// "Suspend X" gives the card as many time counters as the {X} paid
/// ([CR 107.3d](https://yawgatog.com/resources/magic-rules/#R1073d)): "the value of X is chosen by
/// the player taking the special action immediately before they pay that cost." Aeon Chronicler
/// draws a card as each of its two counters comes off, then is cast free and attacks at once.
pub const SUSPEND_X_SCENARIOS: &[Scenario] =
    &[
        Scenario::new("Aeon Chronicler suspended for two draws twice, is cast free and has haste")
            .hand(P0, &[CHRONICLER])
            .battlefield(P0, &[names::ISLAND; 6])
            .library(P0, &[names::ISLAND; 10])
            .library(P1, &[names::ISLAND; 10])
            .actions(&[
                ME.activates(CHRONICLER, 1),
                ME.x(2),
                ME.has(Zone::Exile, CHRONICLER, 1),
                ME.has_cards(Zone::Hand, 0),
                advance_to(3, TurnStep::Upkeep),
                Resolve,
                ME.has_cards(Zone::Hand, 0),
                Resolve,
                ME.has_cards(Zone::Hand, 1),
                advance_to(5, TurnStep::Upkeep),
                Resolve,
                Action::order_trigger(P0, CHRONICLER, 4),
                Resolve,
                ME.chooses(DecisionKind::CastOffer, CHRONICLER),
                Resolve,
                ME.controls(CHRONICLER, 1),
                Resolve,
                ME.has_cards(Zone::Hand, 3),
                ME.pt(CHRONICLER, 3, 3),
            ]),
    ];

/// Madness ([CR 702.35a](https://yawgatog.com/resources/magic-rules/#R70235a)):
/// Fiery Temper discarded to Thirst for Discovery is exiled, cast for its madness cost {R},
/// and ends in its owner's graveyard.
pub const MADNESS_SCENARIOS: &[Scenario] =
    &[
        Scenario::new("Fiery Temper discarded is exiled, cast for madness, and ends in graveyard")
            .interaction(&[THIRST])
            .battlefield(
                P0,
                &[names::ISLAND, names::ISLAND, names::ISLAND, names::MOUNTAIN],
            )
            .hand(P0, &[THIRST, TEMPER])
            .library(
                P0,
                &[
                    props::ARTIFACT.card,
                    props::ARTIFACT.card,
                    props::ARTIFACT.card,
                    names::ISLAND,
                ],
            )
            .battlefield(P1, &[props::GREEN_CREATURE.card])
            .actions(&[
                ME.casts(THIRST),
                Resolve,
                ME.picks(TEMPER),
                ME.yes(),
                ME.targets(props::GREEN_CREATURE.card),
                Resolve,
                ME.has(Zone::Graveyard, TEMPER, 1),
                ME.has(Zone::Exile, TEMPER, 0),
                THEM.controls(props::GREEN_CREATURE.card, 0),
            ]),
    ];

/// Plot ([CR 702.170a-c](https://yawgatog.com/resources/magic-rules/#R702170a)):
/// Slickshot Show-Off is exiled when plotted, cannot be cast that turn, and is cast free
/// from exile as a sorcery on a later turn.
pub const PLOT_SCENARIOS: &[Scenario] = &[Scenario::new(
    "Slickshot Show-Off is plotted to exile, not castable that turn, and cast free later",
)
.hand(P0, &[SHOW_OFF, names::ISLAND])
.battlefield(P0, &[names::MOUNTAIN, names::MOUNTAIN])
.library(P0, &[names::ISLAND; 10])
.library(P1, &[names::ISLAND; 10])
.actions(&[
    ME.activates(SHOW_OFF, 1),
    ME.has(Zone::Exile, SHOW_OFF, 1),
    Action::assert(Assertion::CastAvailable {
        player: P0,
        zone: Zone::Exile,
        card: SHOW_OFF,
        available: false,
    }),
    ME.passes(),
    advance_to(3, TurnStep::PrecombatMain),
    ME.casts(SHOW_OFF),
    Resolve,
    ME.controls(SHOW_OFF, 1),
    ME.has(Zone::Exile, SHOW_OFF, 0),
])];

/// Foretell ([CR 702.143a](https://yawgatog.com/resources/magic-rules/#R702143a)):
/// Kaya's Onslaught is exiled face down for {2}, cannot be cast that turn, and is cast from
/// exile for {W} on a later turn, ending in the graveyard.
pub const FORETELL_SCENARIOS: &[Scenario] = &[Scenario::new(
    "Kaya's Onslaught is foretold to exile, not castable that turn, and cast later to graveyard",
)
.hand(P0, &[ONSLAUGHT, names::PLAINS])
.battlefield(P0, &[names::PLAINS, names::PLAINS, names::PLAINS, BEAR])
.library(P0, &[names::ISLAND; 10])
.library(P1, &[names::ISLAND; 10])
.actions(&[
    ME.activates(ONSLAUGHT, 1),
    ME.has(Zone::Exile, ONSLAUGHT, 1),
    Action::assert(Assertion::CastAvailable {
        player: P0,
        zone: Zone::Exile,
        card: ONSLAUGHT,
        available: false,
    }),
    ME.passes(),
    ME.done_attacking(),
    advance_to(3, TurnStep::PrecombatMain),
    ME.passes(),
    Action::Cast {
        player: P0,
        card: ONSLAUGHT,
        face: FaceIx::FRONT,
        costs: Castings::only(0),
    },
    Resolve,
    ME.pt(BEAR, 3, 2),
    ME.has(Zone::Graveyard, ONSLAUGHT, 1),
    ME.has(Zone::Exile, ONSLAUGHT, 0),
])];

/// Rebound ([CR 702.88a](https://yawgatog.com/resources/magic-rules/#R70288a)):
/// Ephemerate cast from hand is exiled as it resolves, then cast free from exile on the next
/// upkeep and put into the graveyard.
pub const REBOUND_SCENARIOS: &[Scenario] = &[Scenario::new(
    "Ephemerate rebounds to exile on resolution, casts free next upkeep, and goes to graveyard",
)
.battlefield(P0, &[names::PLAINS, BEAR])
.hand(P0, &[EPHEMERATE])
.library(P0, &[names::ISLAND; 10])
.library(P1, &[names::ISLAND; 10])
.actions(&[
    ME.casts(EPHEMERATE),
    Resolve,
    ME.has(Zone::Exile, EPHEMERATE, 1),
    ME.has(Zone::Graveyard, EPHEMERATE, 0),
    ME.controls(BEAR, 1),
    advance_to(3, TurnStep::Upkeep),
    Resolve,
    ME.chooses(DecisionKind::CastOffer, EPHEMERATE),
    Resolve,
    ME.controls(BEAR, 1),
    ME.has(Zone::Exile, EPHEMERATE, 0),
    ME.has(Zone::Graveyard, EPHEMERATE, 1),
])];

/// Granted retrace ([CR 702.81a](https://yawgatog.com/resources/magic-rules/#R70281a)):
/// Six grants retrace to nonland permanent cards in your graveyard during your turn;
/// casting one discards a land and puts the permanent onto the battlefield.
pub const RETRACE_SCENARIOS: &[Scenario] =
    &[
        Scenario::new("Six grants retrace to graveyard permanents on your turn, discarding a land")
            .battlefield(P0, &[SIX, names::FOREST, names::FOREST])
            .graveyard(P0, &[BEARS])
            .hand(P0, &[names::FOREST])
            .library(P0, &[names::ISLAND; 10])
            .library(P1, &[names::ISLAND; 10])
            .actions(&[
                Action::Cast {
                    player: P0,
                    card: BEARS,
                    face: FaceIx::FRONT,
                    costs: Castings::NONE.with_retrace(),
                },
                Resolve,
                ME.controls(BEARS, 1),
                ME.has(Zone::Graveyard, names::FOREST, 1),
                ME.has(Zone::Graveyard, BEARS, 0),
            ]),
    ];

/// Aftermath ([CR 702.127a](https://yawgatog.com/resources/magic-rules/#R702127a)):
/// Cut is cast from hand and goes to the graveyard, then Ribbons is cast from the graveyard
/// and exiled on resolution.
pub const AFTERMATH_SCENARIOS: &[Scenario] = &[Scenario::new(
    "Cut goes to graveyard from hand, then Ribbons casts from graveyard and is exiled",
)
.battlefield(
    P0,
    &[
        names::MOUNTAIN,
        names::MOUNTAIN,
        names::SWAMP,
        names::SWAMP,
        names::SWAMP,
        names::SWAMP,
        names::SWAMP,
    ],
)
.battlefield(P1, &[BEAR])
.hand(P0, &[CUT_RIBBONS])
.library(P0, &[names::ISLAND; 10])
.library(P1, &[names::ISLAND; 10])
.actions(&[
    ME.casts(CUT_RIBBONS),
    Resolve,
    THEM.has(Zone::Graveyard, BEAR, 1),
    ME.has(Zone::Graveyard, CUT_RIBBONS, 1),
    Action::Cast {
        player: P0,
        card: CUT_RIBBONS,
        face: FaceIx::BACK,
        costs: Castings::only(0),
    },
    ME.x(3),
    Resolve,
    THEM.life(17),
    ME.has(Zone::Exile, CUT_RIBBONS, 1),
    ME.has(Zone::Graveyard, CUT_RIBBONS, 0),
])];

/// Disturb ([CR 702.146a](https://yawgatog.com/resources/magic-rules/#R702146a)):
/// Lunarch Veteran is cast transformed as Luminous Phantom from the graveyard, and is exiled
/// instead of going to the graveyard when it dies.
pub const DISTURB_SCENARIOS: &[Scenario] = &[Scenario::new(
    "Lunarch Veteran is cast from graveyard as Luminous Phantom and exiled when it dies",
)
.interaction(&[names::LIGHTNING_BOLT])
.battlefield(P0, &[names::PLAINS, names::PLAINS])
.graveyard(P0, &[VETERAN])
.battlefield(P1, &[names::MOUNTAIN])
.hand(P1, &[names::LIGHTNING_BOLT])
.actions(&[
    Action::Cast {
        player: P0,
        card: VETERAN,
        face: FaceIx::BACK,
        costs: Castings::only(0),
    },
    Resolve,
    ME.controls(PHANTOM, 1),
    ME.passes(),
    THEM.casts(names::LIGHTNING_BOLT),
    THEM.targets(PHANTOM),
    ME.has(Zone::Exile, VETERAN, 1),
    ME.has_cards(Zone::Graveyard, 0),
])];

/// This module's scenarios by the card that has the effect, which the oracles play as
/// that card's ([`crate::library::by_card`]).
pub(crate) static BY_CARD: &[(&str, &[Scenario])] = &[
    (names::LIVING_END, SUSPEND_SCENARIOS),
    (names::AEON_CHRONICLER, SUSPEND_X_SCENARIOS),
    (names::FIERY_TEMPER, MADNESS_SCENARIOS),
    (names::SLICKSHOT_SHOW_OFF, PLOT_SCENARIOS),
    (names::KAYAS_ONSLAUGHT, FORETELL_SCENARIOS),
    (names::EPHEMERATE, REBOUND_SCENARIOS),
    (names::SIX, RETRACE_SCENARIOS),
    (names::CUT_RIBBONS, AFTERMATH_SCENARIOS),
    (names::LUNARCH_VETERAN, DISTURB_SCENARIOS),
];
