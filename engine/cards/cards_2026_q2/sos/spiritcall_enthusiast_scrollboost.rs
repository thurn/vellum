// Generated from the card store by `just card header`: notes go below the end marker.
//! Spiritcall Enthusiast {2}{W}
//! Creature — Cat Cleric, 3/3
//!
//! Whenever one or more tokens you control enter, this creature becomes prepared. (While it's
//! prepared, you may cast a copy of its spell. Doing so unprepares it.)
//!
//! Scrollboost {1}{W}
//! Sorcery
//!
//! One or two target creatures each get +2/+2 until end of turn.
// End of the generated card header.
// Provisional (proof, no-oracle, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::Subject;

const PREPARE: Effect = Effect::SetPrepared {
    objects: this(),
    prepared: true,
};

pub static CARD: CardDef = card_with_shape(
    Card::SpiritcallEnthusiastScrollboost,
    PrintedShape::SpiritcallEnthusiast,
    &[
        Printed::SpiritcallEnthusiast.abilities(&[Ability::triggered(
            &Trigger::of(
                TriggerEvent::Enters,
                Subject::A(Filter::All(&[Filter::Token, yours()])),
            )
            .batched(),
        )
        .effect(&PREPARE)]),
        Printed::Scrollboost.abilities(&[Ability::spell()
            .target(&TargetSpec::creature().range(1, 2))
            .effect(&modify(
                target(),
                &[Modification::ModifyPt(2, 2)],
                Duration::EndOfTurn,
            ))]),
    ],
);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("Spiritcall Enthusiast is prepared once by two tokens")
                .interaction(&[Card::RaiseTheAlarm])
                .battlefield(
                    P0,
                    &[
                        Card::SpiritcallEnthusiastScrollboost,
                        Card::Plains,
                        Card::Plains,
                    ],
                )
                .hand(P0, &[Card::RaiseTheAlarm])
                .actions(&[
                    ME.casts(Card::RaiseTheAlarm),
                    Resolve,
                    Resolve,
                    ME.has(Zone::Exile, "Scrollboost", 1),
                ]),
        ];
}
