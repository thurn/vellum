// Generated from the card store by `just card header`: notes go below the end marker.
//! All Good Things... {3}{G}{U}
//! Enchantment — Saga
//!
//! (As this Saga enters and after your draw step, add a lore counter. Sacrifice after IV.)
//! I, II, III — Draw two cards, then exile a card from your hand.
//! IV — If all cards exiled with this Saga share a card type, you gain 10 life.
// End of the generated card header.
// Provisional (no-oracle, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AllGoodThings
    .abilities(&[
        Ability::chapters::<1, 3>().effect(&sequence(&[
            draw(you(), 2),
            choose(
                you(),
                hand_of(&Players::You),
                Prompt::new(Purpose::Choose)
                    .most(1)
                    .places(Place::Exile, Place::None),
            ),
            exile_linked(those()),
        ])),
        Ability::chapter(4).effect(&if_then(
            Condition::AllShareCardType(Objects::ExiledWithThis),
            &gain_life(you(), 10),
        )),
    ])
    .wordings(&[Wording::of(0).joined(&[Join::Then])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const SAGA: &str = Card::AllGoodThings;

    /// The Saga on the battlefield, with a creature card in its controller's hand.
    const fn after(name: &'static str, saga: &'static [Permanent]) -> Scenario {
        Scenario::new(name)
            .library(P0, &[Card::Island; 10])
            .library(P1, &[Card::Island; 10])
            .hand(P0, &[Prop::Vanilla])
            .permanents(P0, saga)
    }

    const CHAPTER_ONE: &[Permanent] = &[Permanent::new(SAGA).counters(CounterKind::Lore, 1)];
    const CHAPTER_THREE: &[Permanent] = &[Permanent::new(SAGA).counters(CounterKind::Lore, 3)];

    pub const SCENARIOS: &[Scenario] = &[
        // "If there are no exiled cards, you will also gain 10 life."
        after(
            "All Good Things with no exiled cards gains 10 life",
            CHAPTER_THREE,
        )
        .actions(&[advance_to(3, TurnStep::PrecombatMain), Resolve, ME.life(30)]),
        after(
            "A creature and a land exiled share no card type",
            CHAPTER_ONE,
        )
        .actions(&[
            advance_to(3, TurnStep::PrecombatMain),
            Resolve,
            ME.picks(Prop::Vanilla),
            ME.has(Zone::Exile, Prop::Vanilla, 1),
            advance_to(5, TurnStep::PrecombatMain),
            // Only Islands are left in hand, so one is exiled with no question asked.
            Resolve,
            advance_to(7, TurnStep::PrecombatMain),
            Resolve,
            ME.life(20),
        ]),
        after("Two exiled lands share a card type", CHAPTER_ONE).actions(&[
            advance_to(3, TurnStep::PrecombatMain),
            Resolve,
            ME.picks(Card::Island),
            advance_to(5, TurnStep::PrecombatMain),
            Resolve,
            ME.picks(Card::Island),
            advance_to(7, TurnStep::PrecombatMain),
            Resolve,
            ME.life(30),
        ]),
    ];
}
