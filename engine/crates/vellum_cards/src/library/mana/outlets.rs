//! Outlet mana abilities ([CR 605.3b](https://yawgatog.com/resources/magic-rules/#R6053b)).

use crate::{names, props};
use vellum_engine::card::{Colors, ManaColor};
use vellum_engine::{DecisionKind, TurnStep, Zone};
use vellum_scenario::{P0, P1, Pick, Scenario};
use vellum_scenario_types::{ME, Resolve, THEM, advance_to, stack};

/// Outlet mana abilities (CR 605.3b): activated at priority without using the stack, floating
/// mana that can pay for a spell in the same step and empties when the step ends.
pub const OUTLET_MANA: &[Scenario] = &[
    Scenario::new("An outlet sacrifices an artifact at priority and {C}{C} floats")
        .battlefield(
            P0,
            &[names::KRARK_CLAN_IRONWORKS, props::COLORLESS_CREATURE.card],
        )
        .actions(&[
            ME.activates(names::KRARK_CLAN_IRONWORKS, 0),
            ME.picks(props::COLORLESS_CREATURE.card),
            stack(0),
            ME.controls(props::COLORLESS_CREATURE.card, 0),
            ME.has(Zone::Graveyard, props::COLORLESS_CREATURE.card, 1),
            ME.mana(ManaColor::Colorless, 2),
        ]),
    Scenario::new("Mana floated by an outlet pays for a spell cast in the same step")
        .battlefield(
            P0,
            &[names::KRARK_CLAN_IRONWORKS, props::COLORLESS_CREATURE.card],
        )
        .hand(P0, &[props::EQUIPMENT.card])
        .actions(&[
            ME.activates(names::KRARK_CLAN_IRONWORKS, 0),
            ME.picks(props::COLORLESS_CREATURE.card),
            ME.mana(ManaColor::Colorless, 2),
            ME.casts(props::EQUIPMENT.card),
            // The Ironworks could still sacrifice itself: paying from the pool is a choice.
            ME.answers(DecisionKind::PaymentPlan, Pick::Plan { i: 0 }),
            Resolve,
            ME.controls(props::EQUIPMENT.card, 1),
            ME.mana(ManaColor::Colorless, 1),
        ]),
    Scenario::new("Unspent mana from an outlet empties when the step ends")
        .battlefield(
            P0,
            &[names::KRARK_CLAN_IRONWORKS, props::COLORLESS_CREATURE.card],
        )
        .actions(&[
            ME.activates(names::KRARK_CLAN_IRONWORKS, 0),
            ME.picks(props::COLORLESS_CREATURE.card),
            ME.mana(ManaColor::Colorless, 2),
            advance_to(1, TurnStep::BeginningOfCombat),
            ME.mana(ManaColor::Colorless, 0),
        ]),
    Scenario::new("An outlet with no other artifact sacrifices itself without asking")
        .battlefield(P0, &[names::KRARK_CLAN_IRONWORKS])
        .hand(P0, &[props::EQUIPMENT.card])
        .actions(&[
            ME.activates(names::KRARK_CLAN_IRONWORKS, 0),
            stack(0),
            ME.controls(names::KRARK_CLAN_IRONWORKS, 0),
            ME.has(Zone::Graveyard, names::KRARK_CLAN_IRONWORKS, 1),
            ME.mana(ManaColor::Colorless, 2),
        ]),
    Scenario::new("Two identical artifacts are one candidate for an outlet")
        .battlefield(
            P0,
            &[
                names::KRARK_CLAN_IRONWORKS,
                props::COLORLESS_CREATURE.card,
                props::COLORLESS_CREATURE.card,
            ],
        )
        .actions(&[
            ME.activates(names::KRARK_CLAN_IRONWORKS, 0),
            ME.deciding(DecisionKind::ChooseObject, 2),
            ME.picks(props::COLORLESS_CREATURE.card),
            ME.controls(props::COLORLESS_CREATURE.card, 1),
            ME.has(Zone::Graveyard, props::COLORLESS_CREATURE.card, 1),
            ME.mana(ManaColor::Colorless, 2),
        ]),
    Scenario::new("A four-mana spell with no lands is paid by sacrificing two artifacts")
        .battlefield(
            P0,
            &[
                names::KRARK_CLAN_IRONWORKS,
                props::COLORLESS_CREATURE.card,
                props::COLORLESS_CREATURE.card,
            ],
        )
        .hand(P0, &[names::KRARK_CLAN_IRONWORKS])
        .actions(&[
            // The first activation must take an Ornithopter: giving up the Ironworks first
            // leaves {4} unpayable, so it is not offered. The second may take either.
            ME.casts(names::KRARK_CLAN_IRONWORKS),
            ME.deciding(DecisionKind::ChooseObject, 2),
            ME.picks(props::COLORLESS_CREATURE.card),
            ME.answers(DecisionKind::PaymentPlan, Pick::Plan { i: 0 }),
            Resolve,
            ME.controls(names::KRARK_CLAN_IRONWORKS, 2),
            ME.controls(props::COLORLESS_CREATURE.card, 0),
            ME.has(Zone::Graveyard, props::COLORLESS_CREATURE.card, 2),
            ME.mana(ManaColor::Colorless, 0),
        ]),
    Scenario::new("Mana Crypt is tapped for mana and then sacrificed in one payment")
        .interaction(&[names::MANA_CRYPT])
        .battlefield(P0, &[names::KRARK_CLAN_IRONWORKS, names::MANA_CRYPT])
        .hand(P0, &[names::KRARK_CLAN_IRONWORKS])
        .actions(&[
            // Mana Crypt's {C}{C} floats, then the Ironworks sacrifices it for {C}{C} more, so
            // the Ironworks need not sacrifice itself.
            ME.casts(names::KRARK_CLAN_IRONWORKS),
            ME.answers(
                DecisionKind::PaymentPlan,
                Pick::Card {
                    card: names::MANA_CRYPT,
                },
            ),
            ME.mana(ManaColor::Colorless, 2),
            ME.picks(names::MANA_CRYPT),
            ME.answers(DecisionKind::PaymentPlan, Pick::Plan { i: 0 }),
            Resolve,
            ME.controls(names::KRARK_CLAN_IRONWORKS, 2),
            ME.has(Zone::Graveyard, names::MANA_CRYPT, 1),
            ME.mana(ManaColor::Colorless, 0),
        ]),
    Scenario::new("The Ironworks sacrifices itself as the last activation of a payment")
        .battlefield(
            P0,
            &[names::KRARK_CLAN_IRONWORKS, props::COLORLESS_CREATURE.card],
        )
        .hand(P0, &[names::KRARK_CLAN_IRONWORKS])
        .actions(&[
            // Only the Ornithopter first and the Ironworks itself second pays {4}: nothing is
            // asked.
            ME.casts(names::KRARK_CLAN_IRONWORKS),
            Resolve,
            ME.controls(names::KRARK_CLAN_IRONWORKS, 1),
            ME.has(Zone::Graveyard, names::KRARK_CLAN_IRONWORKS, 1),
            ME.has(Zone::Graveyard, props::COLORLESS_CREATURE.card, 1),
        ]),
    Scenario::new(
        "Shrapnel Blast keeps an artifact for its own cost that the Ironworks can't take",
    )
    .interaction(&[names::SHRAPNEL_BLAST])
    .battlefield(
        P0,
        &[
            names::KRARK_CLAN_IRONWORKS,
            props::COLORLESS_CREATURE.card,
            names::MOUNTAIN,
        ],
    )
    .hand(P0, &[names::SHRAPNEL_BLAST])
    .actions(&[
        // Either artifact may pay {C}{C} toward {1}{R}, but once one is gone the Ironworks
        // is not offered again: the other must stay for Shrapnel Blast's sacrifice.
        ME.casts(names::SHRAPNEL_BLAST),
        ME.targets_player(THEM),
        ME.deciding(DecisionKind::ChooseObject, 2),
        ME.picks(props::COLORLESS_CREATURE.card),
        Resolve,
        THEM.life(15),
        ME.has(Zone::Graveyard, props::COLORLESS_CREATURE.card, 1),
        ME.has(Zone::Graveyard, names::KRARK_CLAN_IRONWORKS, 1),
        ME.mana(ManaColor::Colorless, 1),
    ]),
    Scenario::new("An artifact sacrificed to the Ironworks pays Mana Tithe's {1}")
        .interaction(&[names::MANA_TITHE])
        .battlefield(
            P0,
            &[names::KRARK_CLAN_IRONWORKS, props::COLORLESS_CREATURE.card],
        )
        .hand(P0, &[props::COLORLESS_CREATURE.card])
        .battlefield(P1, &[names::PLAINS])
        .hand(P1, &[names::MANA_TITHE])
        .actions(&[
            ME.casts(props::COLORLESS_CREATURE.card),
            ME.passes(),
            THEM.casts(names::MANA_TITHE),
            ME.passes(),
            ME.yes(),
            ME.picks(props::COLORLESS_CREATURE.card),
            // {C}{C} floats: paying {1} from it, or sacrificing the Ironworks too.
            ME.answers(DecisionKind::PaymentPlan, Pick::Plan { i: 0 }),
            Resolve,
            ME.controls(props::COLORLESS_CREATURE.card, 1),
            ME.controls(names::KRARK_CLAN_IRONWORKS, 1),
            ME.has(Zone::Graveyard, props::COLORLESS_CREATURE.card, 1),
            ME.mana(ManaColor::Colorless, 1),
        ]),
];

/// "{1}: Add one mana of any color. Activate only once each turn." needs no untapped source, and
/// its limit holds at priority and in a payment alike until the next turn ([CR 602.5b]).
///
/// [CR 602.5b]: https://yawgatog.com/resources/magic-rules/#R6025b
pub const ONCE_EACH_TURN: &[Scenario] = &[
    Scenario::new("Barrels of Blasting Jelly turns {1} into {R} once each turn")
        .interaction(&[names::LIGHTNING_BOLT])
        .battlefield(
            P0,
            &[
                names::BARRELS_OF_BLASTING_JELLY,
                names::PLAINS,
                names::PLAINS,
            ],
        )
        .hand(P0, &[names::LIGHTNING_BOLT, names::LIGHTNING_BOLT])
        .library(P0, &[names::PLAINS; 3])
        .library(P1, &[names::PLAINS; 3])
        .actions(&[
            ME.casts(names::LIGHTNING_BOLT),
            ME.targets_player(THEM),
            Resolve,
            THEM.life(17),
            ME.tapped(names::PLAINS, 1),
            ME.tapped(names::BARRELS_OF_BLASTING_JELLY, 0),
            // Only passing is legal: the other Plains can't become {R} this turn.
            ME.deciding(DecisionKind::Priority, 1),
            advance_to(3, TurnStep::PrecombatMain),
            ME.casts(names::LIGHTNING_BOLT),
            ME.targets_player(THEM),
            Resolve,
            THEM.life(14),
        ]),
    Scenario::new("Barrels of Blasting Jelly activated at priority can't pay again that turn")
        .interaction(&[names::LIGHTNING_BOLT])
        .battlefield(
            P0,
            &[
                names::BARRELS_OF_BLASTING_JELLY,
                names::PLAINS,
                names::PLAINS,
            ],
        )
        .hand(P0, &[names::LIGHTNING_BOLT, names::LIGHTNING_BOLT])
        .actions(&[
            ME.activates(names::BARRELS_OF_BLASTING_JELLY, 0),
            ME.chooses_color(Colors::RED),
            stack(0),
            ME.mana(ManaColor::Red, 1),
            ME.tapped(names::PLAINS, 1),
            ME.casts(names::LIGHTNING_BOLT),
            ME.targets_player(THEM),
            Resolve,
            THEM.life(17),
            ME.deciding(DecisionKind::Priority, 1),
        ]),
];
