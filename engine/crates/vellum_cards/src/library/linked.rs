//! Linked abilities ([CR 607](https://yawgatog.com/resources/magic-rules/#R607)).

use vellum_card::{Castings, CounterKind, FaceIx};
use vellum_engine::{TurnStep, Zone};
use vellum_scenario::{Action, Assertion, P0, P1, Permanent, Scenario};
use vellum_scenario_types::{ME, Resolve, THEM, advance_to};

use crate::tokens::{ROGUE_TOKEN, TREASURE_TOKEN};
use crate::{names, props};

/// The 2/2 token that Pinnacle Starcage creates.
const ROBOT_TOKEN: &str = "Robot Token";
/// The 0/1 token that Nest Invader creates.
const SPAWN_TOKEN: &str = "Eldrazi Spawn Token";
const ALARM: &str = names::RAISE_THE_ALARM;
const SOLDIER_TOKEN: &str = "Soldier Token";
const STARCAGE: &str = names::PINNACLE_STARCAGE;
const CONVERTER: &str = names::CURRENCY_CONVERTER;
/// "Discard a card: Regenerate this creature."
const GNOMES: &str = names::PATCHWORK_GNOMES;
const WAVE: &str = names::PARALLAX_WAVE;
const BATTLEMENT: &str = names::LUMBERING_BATTLEMENT;
const GISELA: &str = names::GISELA_THE_BROKEN_BLADE;
const BRUNA: &str = names::BRUNA_THE_FADING_LIGHT;
const BRISELA: &str = names::BRISELA_VOICE_OF_NIGHTMARES;
const GEMRAZER: &str = names::GEMRAZER;
const NATURALIZE: &str = names::NATURALIZE;

/// A card another object's effect exiled is not among the cards exiled with this one
/// ([CR 607.2a](https://yawgatog.com/resources/magic-rules/#R6072a)): "The second ability
/// refers only to cards in the exile zone that were put there as a result of an instruction
/// to exile them in the first ability." So the ability that puts one of them into a
/// graveyard finds none.
pub const SCENARIOS: &[Scenario] =
    &[
        Scenario::new("A card exiled by another permanent is not exiled with this one")
            .permanents(
                P0,
                &[Permanent::new(CONVERTER), Permanent::new(names::PLAINS)],
            )
            .hand(P0, &[props::ARTIFACT.card, names::ISLAND])
            .library(P0, &[names::PLAINS])
            .permanents(P1, &[Permanent::new(props::VANILLA.card)])
            .library(P1, &[names::PLAINS])
            .actions(&[
                Action::cast(P0, props::ARTIFACT.card),
                // The artifact, then its trigger, whose one target is the creature.
                Action::Resolve,
                Action::Resolve,
                Action::assert(Assertion::Count {
                    player: P1,
                    zone: Zone::Exile,
                    card: Some(props::VANILLA.card),
                    count: 1,
                }),
                Action::activate(P0, CONVERTER, 2),
                Action::Resolve,
                Action::assert(Assertion::Count {
                    player: P1,
                    zone: Zone::Exile,
                    card: Some(props::VANILLA.card),
                    count: 1,
                }),
                Action::assert(Assertion::Controls {
                    player: P0,
                    card: ROGUE_TOKEN,
                    count: 0,
                }),
            ]),
    ];

/// Cards exiled "until this artifact leaves the battlefield" are exiled with it too
/// ([CR 607.2a]), so another of its abilities finds them. Moved to a graveyard, a card has
/// nothing left to return as the artifact leaves (see CR 610.3).
///
/// [CR 607.2a]: https://yawgatog.com/resources/magic-rules/#R6072a
pub const EXILED_UNTIL: &[Scenario] = &[
    Scenario::new("each card exiled until a permanent leaves is exiled with it")
        .battlefield(P0, &[names::PLAINS; 13])
        .interaction(&[ALARM])
        .hand(P0, &[ALARM, STARCAGE])
        .permanents(
            P1,
            &[
                Permanent::new(props::VANILLA.card),
                Permanent::new(props::EQUIPMENT.card),
                Permanent::new(props::FLIER.card),
            ],
        )
        .actions(&[
            Action::cast(P0, ALARM),
            Action::Resolve,
            ME.controls(SOLDIER_TOKEN, 2),
            Action::cast(P0, STARCAGE),
            Action::Resolve,
            Action::Resolve,
            THEM.has(Zone::Exile, props::VANILLA.card, 1),
            THEM.has(Zone::Exile, props::EQUIPMENT.card, 1),
            THEM.controls(props::FLIER.card, 1),
            ME.controls(SOLDIER_TOKEN, 0),
            ME.activates(STARCAGE, 1),
            Action::Resolve,
            THEM.has(Zone::Graveyard, props::VANILLA.card, 1),
            THEM.has(Zone::Graveyard, props::EQUIPMENT.card, 1),
            // One for each card, and none for the tokens.
            ME.controls(ROBOT_TOKEN, 2),
            ME.has(Zone::Graveyard, STARCAGE, 1),
            THEM.controls(props::VANILLA.card, 0),
        ]),
    Scenario::new("cards exiled until a permanent leaves return if it leaves first")
        .interaction(&[names::NATURALIZE, ALARM])
        .battlefield(P0, &[names::PLAINS; 13])
        // The instant gives its owner a choice while an ability is on the stack.
        .hand(P0, &[ALARM, STARCAGE])
        .battlefield(P1, &[props::VANILLA.card, names::FOREST, names::FOREST])
        .hand(P1, &[names::NATURALIZE])
        .actions(&[
            Action::cast(P0, STARCAGE),
            Action::Resolve,
            Action::Resolve,
            THEM.has(Zone::Exile, props::VANILLA.card, 1),
            ME.activates(STARCAGE, 1),
            ME.passes(),
            THEM.casts(names::NATURALIZE),
            Action::Resolve,
            THEM.controls(props::VANILLA.card, 1),
            Action::Resolve,
            ME.controls(ROBOT_TOKEN, 0),
            THEM.controls(props::VANILLA.card, 1),
        ]),
];

/// An ability that resolves after its source has left still links what it exiles to that source, and
/// the source's other ability, waiting on the stack, finds it (see [CR 113.7a]): "Once activated or
/// triggered, an ability exists on the stack independently of its source." Currency Converter's
/// second ability puts into the graveyard the card that its first exiled once it was destroyed.
///
/// [CR 113.7a]: https://yawgatog.com/resources/magic-rules/#R1137a
pub const SOURCE_LEFT: &[Scenario] = &[Scenario::new(
    "a card exiled by an ability whose source has left is exiled with that source",
)
.interaction(&[GNOMES, NATURALIZE])
.battlefield(P0, &[CONVERTER, GNOMES, names::FOREST, names::FOREST])
.hand(P0, &[NATURALIZE, names::ISLAND])
.actions(&[
    ME.activates(CONVERTER, 2),
    // Discarding the Island to regenerate the Gnomes triggers the Converter.
    ME.activates(GNOMES, 0),
    ME.picks(names::ISLAND),
    ME.casts(NATURALIZE),
    ME.targets(CONVERTER),
    Resolve,
    ME.has(Zone::Graveyard, CONVERTER, 1),
    Resolve,
    ME.yes(),
    ME.has(Zone::Exile, names::ISLAND, 1),
    Resolve,
    Resolve,
    ME.has(Zone::Graveyard, names::ISLAND, 1),
    ME.controls(TREASURE_TOKEN, 1),
])];

/// Gisela and Bruna meld into Brisela at P0's first end step.
const MELDS: Scenario = Scenario::new("melds")
    .interaction(&[GISELA, BRUNA, BRISELA])
    .at(1, P0, TurnStep::PostcombatMain);

/// Every card of a melded or merged permanent is exiled with what exiled it (see [CR 713.8c]): "If
/// an effect can find the new object that a melded permanent becomes as it leaves the battlefield,
/// it finds both cards." So Parallax Wave returns them all. A token that a card merged with is no
/// card, and the card that was with it returns alone.
///
/// [CR 713.8c]: https://yawgatog.com/resources/magic-rules/#R7138c
pub const EVERY_CARD_OF_A_PILE: &[Scenario] = &[
    MELDS
        .titled("both cards of a melded permanent are exiled with what exiled it")
        .interaction(&[GISELA, BRUNA, BRISELA, NATURALIZE])
        .permanents(
            P0,
            &[
                Permanent::new(GISELA),
                Permanent::new(BRUNA),
                Permanent::new(WAVE).counters(CounterKind::Fade, 5),
                Permanent::new(names::FOREST),
                Permanent::new(names::FOREST),
            ],
        )
        .hand(P0, &[NATURALIZE])
        .actions(&[
            advance_to(1, TurnStep::End),
            Resolve,
            ME.controls(BRISELA, 1),
            ME.activates(WAVE, 2),
            Resolve,
            ME.has(Zone::Exile, GISELA, 1),
            ME.has(Zone::Exile, BRUNA, 1),
            ME.casts(NATURALIZE),
            Resolve,
            Resolve,
            ME.controls(GISELA, 1),
            ME.controls(BRUNA, 1),
        ]),
    Scenario::new("the card merged with a token is exiled with what exiled them")
        // The setup's token is one that Nest Invader creates.
        .interaction(&[GEMRAZER, NATURALIZE, names::NEST_INVADER])
        .permanents(
            P0,
            &[
                Permanent::token(SPAWN_TOKEN),
                Permanent::new(WAVE).counters(CounterKind::Fade, 5),
                Permanent::new(names::FOREST),
                Permanent::new(names::FOREST),
                Permanent::new(names::FOREST),
                Permanent::new(names::FOREST),
                Permanent::new(names::FOREST),
            ],
        )
        .hand(P0, &[GEMRAZER, NATURALIZE, names::NEST_INVADER])
        .actions(&[
            Action::Cast {
                player: P0,
                card: GEMRAZER,
                face: FaceIx::FRONT,
                // Its mutate cost.
                costs: Castings::only(0),
            },
            Resolve,
            ME.yes(),
            ME.activates(WAVE, 2),
            Resolve,
            ME.has(Zone::Exile, GEMRAZER, 1),
            ME.casts(NATURALIZE),
            Resolve,
            Resolve,
            ME.controls(GEMRAZER, 1),
            ME.controls(SPAWN_TOKEN, 0),
        ]),
];

/// The same of what is exiled until a permanent leaves the battlefield: Lumbering Battlement gets
/// +2/+2 for each of the two cards, and both return as it leaves.
pub const PILE_EXILED_UNTIL: &[Scenario] = &[MELDS
    .titled("both cards of a melded permanent exiled until a permanent leaves are exiled with it")
    .permanents(P0, &[Permanent::new(GISELA), Permanent::new(BRUNA)])
    .battlefield(P0, &[names::PLAINS; 5])
    .hand(P0, &[BATTLEMENT])
    .battlefield(P1, &[names::ISLAND; 3])
    .hand(P1, &[props::REMOVAL.card])
    .library(P0, &[names::PLAINS, names::PLAINS])
    .library(P1, &[names::PLAINS, names::PLAINS, names::PLAINS])
    .actions(&[
        advance_to(1, TurnStep::End),
        Resolve,
        advance_to(3, TurnStep::PrecombatMain),
        ME.casts(BATTLEMENT),
        Resolve,
        Resolve,
        ME.picks_up_to(BRISELA),
        ME.has(Zone::Exile, GISELA, 1),
        ME.has(Zone::Exile, BRUNA, 1),
        ME.pt(BATTLEMENT, 8, 9),
        advance_to(4, TurnStep::PrecombatMain),
        THEM.casts(props::REMOVAL.card),
        Resolve,
        ME.has(Zone::Hand, BATTLEMENT, 1),
        ME.controls(GISELA, 1),
        ME.controls(BRUNA, 1),
    ])];

/// This module's scenarios by the card that has the effect, which the oracles play as
/// that card's ([`crate::library::by_card`]).
pub(crate) static BY_CARD: &[(&str, &[Scenario])] = &[
    (names::CURRENCY_CONVERTER, SCENARIOS),
    (STARCAGE, EXILED_UNTIL),
    (CONVERTER, SOURCE_LEFT),
    (WAVE, EVERY_CARD_OF_A_PILE),
    (BATTLEMENT, PILE_EXILED_UNTIL),
];
