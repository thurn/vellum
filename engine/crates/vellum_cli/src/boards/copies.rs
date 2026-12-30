//! Boards where spells or permanents become copies.

use vellum_card_names::names::{
    BEAST_WHISPERER, DOUBLE_VISION, DROWNYARD_BEHEMOTH, GRIZZLY_BEARS, IRAXXA_EMPRESS_OF_MARS,
    ISLAND, LIGHTNING_BOLT, LLANOWAR_ELVES, MARCH_FROM_VELIS_VEL, MOTHER_OF_RUNES, MOUNTAIN,
    OKETRAS_MONUMENT, ORNITHOPTER, PLAINS, PLANAR_NEXUS, RADIATE, ULALEK_FUSED_ATROCITY, WASTES,
    WRENNS_RESOLVE,
};
use vellum_engine::{DecisionKind, TurnStep};
use vellum_scenario::{Action, P0, P1, Permanent, Pick, Scenario};

use super::shorthand::LANDS;

pub(super) const COPIES: &[Scenario] = &[
    // The model is the only legal target. The land matches even a type absent from the deck.
    Scenario::new("choice-nonbasic-land-type")
        .at(3, P0, TurnStep::PrecombatMain)
        .battlefield(P0, &[ISLAND, ISLAND, ISLAND, PLANAR_NEXUS, GRIZZLY_BEARS])
        .hand(P0, &[MARCH_FROM_VELIS_VEL, ISLAND])
        .library(P0, LANDS)
        .library(P1, LANDS)
        .actions(&[Action::cast(P0, MARCH_FROM_VELIS_VEL), Action::Resolve]),
    // Only the cast from exile triggers Iraxxa. Double Vision copies the hand spell
    // without casting the copy. Both players can respond while the trigger is on top.
    Scenario::new("paradox")
        .at(4, P0, TurnStep::PrecombatMain)
        .battlefield(
            P0,
            &[
                IRAXXA_EMPRESS_OF_MARS,
                BEAST_WHISPERER,
                DOUBLE_VISION,
                DROWNYARD_BEHEMOTH,
                MOUNTAIN,
                MOUNTAIN,
                MOUNTAIN,
            ],
        )
        .hand(P0, &[WRENNS_RESOLVE, LIGHTNING_BOLT])
        .library(P0, &[ORNITHOPTER, ISLAND, PLAINS, MOUNTAIN, ISLAND, PLAINS])
        .battlefield(P1, &[MOUNTAIN])
        .hand(P1, &[LIGHTNING_BOLT])
        .library(P1, LANDS)
        .actions(&[
            Action::cast(P0, WRENNS_RESOLVE),
            Action::Resolve,
            Action::cast(P0, ORNITHOPTER),
        ]),
    // The opponent casts Lightning Bolt at the human, who copies it with Radiate and orders the
    // copies for the opponent and three creatures.
    Scenario::new("choice-copy-player-order")
        .at(4, P1, TurnStep::PrecombatMain)
        .battlefield(
            P0,
            &[
                GRIZZLY_BEARS,
                LLANOWAR_ELVES,
                MOUNTAIN,
                MOUNTAIN,
                MOUNTAIN,
                MOUNTAIN,
                MOUNTAIN,
            ],
        )
        .hand(P0, &[RADIATE])
        .library(P0, LANDS)
        .battlefield(P1, &[MOTHER_OF_RUNES, MOUNTAIN])
        .hand(P1, &[LIGHTNING_BOLT])
        .library(P1, LANDS)
        .actions(&[
            Action::cast(P1, LIGHTNING_BOLT),
            Action::answer(P1, DecisionKind::Target, Pick::Player { player: P0 }),
            Action::cast(P0, RADIATE),
            Action::Resolve,
        ]),
    // The human casts Drownyard Behemoth, puts Ulalek's trigger above those of two other
    // permanents, pays {C}{C} and picks which of the two other abilities to copy first.
    Scenario::new("choice-copy-ability-order")
        .at(3, P0, TurnStep::PrecombatMain)
        .battlefield(
            P0,
            &[BEAST_WHISPERER, OKETRAS_MONUMENT, ULALEK_FUSED_ATROCITY],
        )
        .permanents(P0, &[Permanent::new(WASTES); 11])
        .hand(P0, &[DROWNYARD_BEHEMOTH])
        .library(P0, LANDS)
        .library(P1, LANDS)
        .actions(&[
            Action::cast(P0, DROWNYARD_BEHEMOTH),
            Action::order_trigger(P0, BEAST_WHISPERER, 0),
            Action::order_trigger(P0, OKETRAS_MONUMENT, 1),
            Action::answer(P0, DecisionKind::YesNo, Pick::Yes),
        ]),
];
