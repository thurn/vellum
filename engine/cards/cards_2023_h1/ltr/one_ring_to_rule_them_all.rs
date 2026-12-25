// Generated from the card store by `just card header`: notes go below the end marker.
//! One Ring to Rule Them All {2}{B}{B}
//! Enchantment — Saga
//!
//! (As this Saga enters and after your draw step, add a lore counter. Sacrifice after III.)
//! I — The Ring tempts you, then each player mills cards equal to your Ring-bearer's power.
//! II — Destroy all nonlegendary creatures.
//! III — Each opponent loses 1 life for each creature card in that player's graveyard.
// End of the generated card header.

use crate::prelude::*;

pub static CARD: CardDef = Printed::OneRingToRuleThemAll
    .abilities(&[
        Ability::chapter(1).effect(&sequence(&[
            ring_tempts(you()),
            Effect::Mill {
                player: each_player(),
                count: Amount::Power(permanents(Filter::RingBearer(&Players::You))),
            },
        ])),
        Ability::chapter(2).effect(&destroy(permanents(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Not(&Filter::Supertypes(Supertypes::LEGENDARY)),
        ])))),
        Ability::chapter(3).effect(&for_each_player(
            each_opponent(),
            &Effect::LoseLife {
                player: that_player(),
                amount: Amount::Count(&cards_in(Zone::Graveyard, &Players::ThatPlayer, creature())),
            },
        )),
    ])
    .wordings(&[Wording::of(0).joined(&[Join::Then])])
    .card()
    .creating(&[
        crate::designations::RING_LEVELS[0],
        crate::designations::RING_LEVELS[1],
        crate::designations::RING_LEVELS[2],
        crate::designations::RING_LEVELS[3],
    ]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const SAGA: &str = Card::OneRingToRuleThemAll;
    const LEGEND: &str = Card::IsamaruHoundOfKonda;

    /// The Saga with `lore` counters in its controller's draw step, about to gain another.
    const fn before(name: &'static str, lore: &'static [Permanent]) -> Scenario {
        Scenario::new(name)
            .permanents(P0, lore)
            .library(P0, &[Card::Swamp; 3])
            .at(3, P0, TurnStep::Draw)
    }

    pub const SCENARIOS: &[Scenario] = &[
        before(
            "chapter II spares a legendary creature and one that regenerates",
            &[
                Permanent::new(SAGA).counters(CounterKind::Lore, 1),
                Permanent::new(LEGEND),
                Permanent::new(Prop::Flier),
                Permanent::new(Card::Plains),
            ],
        )
        .interaction(&[LEGEND])
        .battlefield(P1, &[Prop::Vanilla, Prop::Artifact])
        .hand(P0, &[Prop::Regeneration])
        .actions(&[
            advance_to(3, TurnStep::PrecombatMain),
            stack(1),
            ME.casts(Prop::Regeneration),
            ME.targets(Prop::Flier),
            Resolve,
            Resolve,
            ME.controls(LEGEND, 1),
            ME.controls(Prop::Flier, 1),
            THEM.controls(Prop::Vanilla, 0),
            THEM.controls(Prop::Artifact, 1),
        ]),
        before(
            "chapter III counts only the creature cards in the opponent's own graveyard",
            &[Permanent::new(SAGA).counters(CounterKind::Lore, 2)],
        )
        .graveyard(P0, &[Prop::Vanilla])
        .graveyard(P1, &[Prop::Vanilla, Prop::Flier, Prop::Artifact])
        .actions(&[
            advance_to(3, TurnStep::PrecombatMain),
            stack(1),
            Resolve,
            THEM.life(18),
            ME.life(20),
        ]),
    ];
}
