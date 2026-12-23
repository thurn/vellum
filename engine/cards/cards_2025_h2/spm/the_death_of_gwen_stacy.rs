// Generated from the card store by `just card header`: notes go below the end marker.
//! The Death of Gwen Stacy {2}{B}
//! Enchantment — Saga
//!
//! (As this Saga enters and after your draw step, add a lore counter. Sacrifice after III.)
//! I — Destroy target creature.
//! II — Each player may discard a card. Each player who doesn't loses 3 life.
//! III — Exile any number of target players' graveyards.
// End of the generated card header.
// Provisional (oracle-gap, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TheDeathOfGwenStacy
    .abilities(&[
        Ability::chapter(1)
            .target(&TargetSpec::creature())
            .effect(&destroy(target())),
        Ability::chapter(2).effect(&for_each_player(
            each_player(),
            &sequence(&[
                may(that_player(), &discard(that_player(), 1)),
                if_then(
                    Condition::Not(&Condition::Did),
                    &lose_life(that_player(), 3),
                ),
            ]),
        )),
        Ability::chapter(3)
            .target(&TargetSpec::up_to(u8::MAX, TargetKind::Player, Filter::Any))
            .effect(&exile(cards_in(
                Zone::Graveyard,
                &nth_target_player(0),
                Filter::Any,
            ))),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const SAGA: &str = Card::TheDeathOfGwenStacy;

    /// The Saga with `lore` counters in its controller's draw step, about to gain another.
    const fn before(name: &'static str, lore: &'static [Permanent]) -> Scenario {
        Scenario::new(name)
            .permanents(P0, lore)
            .library(P0, &[Card::Swamp; 3])
            .at(3, P0, TurnStep::Draw)
    }

    pub const SCENARIOS: &[Scenario] = &[
        before(
            "each player who declines to discard loses 3 life",
            &[Permanent::new(SAGA).counters(CounterKind::Lore, 1)],
        )
        .hand(P0, &[Prop::Vanilla])
        .hand(P1, &[Prop::Flier])
        .actions(&[
            advance_to(3, TurnStep::PrecombatMain),
            stack(1),
            Resolve,
            ME.no(),
            THEM.yes(),
            ME.life(17),
            ME.has(Zone::Hand, Prop::Vanilla, 1),
            THEM.life(20),
            THEM.has(Zone::Graveyard, Prop::Flier, 1),
        ]),
        before(
            "both chosen players' graveyards are exiled",
            &[Permanent::new(SAGA).counters(CounterKind::Lore, 2)],
        )
        .graveyard(P0, &[Prop::Vanilla])
        .graveyard(P1, &[Prop::Flier])
        .actions(&[
            ME.target_count(2),
            ME.targets_player(ME),
            stack(1),
            Resolve,
            ME.has(Zone::Exile, Prop::Vanilla, 1),
            THEM.has(Zone::Exile, Prop::Flier, 1),
            ME.has(Zone::Graveyard, SAGA, 1),
        ]),
        before(
            "only the chosen player's graveyard is exiled",
            &[Permanent::new(SAGA).counters(CounterKind::Lore, 2)],
        )
        .graveyard(P0, &[Prop::Vanilla])
        .graveyard(P1, &[Prop::Flier])
        .actions(&[
            ME.target_count(1),
            ME.targets_player(THEM),
            stack(1),
            Resolve,
            ME.has(Zone::Graveyard, Prop::Vanilla, 1),
            THEM.has(Zone::Exile, Prop::Flier, 1),
        ]),
    ];
}
