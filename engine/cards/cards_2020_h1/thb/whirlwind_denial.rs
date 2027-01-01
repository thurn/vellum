// Generated from the card store by `just card header`: notes go below the end marker.
//! Whirlwind Denial {2}{U}
//! Instant
//!
//! For each spell and ability your opponents control, counter it unless its controller pays {4}.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::WhirlwindDenial
    .abilities(&[Ability::spell().effect(&Effect::OnStack(
        StackEffect::CounterOpponentsUnlessPaid(mana("{4}")),
    ))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[
        // Both abilities have one source, so only their places on the stack tell them apart.
        // Each token gains 1 life, and the payment saves one of the two triggers.
        Scenario::new("Whirlwind Denial asks about each of two triggers of one creature")
            .interaction(&[Card::SoulWarden, Card::RaiseTheAlarm])
            .battlefield(
                P0,
                &[
                    Card::SoulWarden,
                    Card::Plains,
                    Card::Plains,
                    Card::Plains,
                    Card::Plains,
                    Card::Plains,
                    Card::Plains,
                    Card::Plains,
                    Card::Plains,
                    Card::Plains,
                    Card::Plains,
                ],
            )
            .hand(P0, &[Card::RaiseTheAlarm])
            .battlefield(P1, &[Card::Island; 3])
            .hand(P1, &[Card::WhirlwindDenial])
            .actions(&[
                ME.casts(Card::RaiseTheAlarm),
                Resolve,
                stack(2),
                ME.passes(),
                THEM.casts(Card::WhirlwindDenial),
                Resolve,
                ME.yes(),
                ME.no(),
                stack(1),
                Resolve,
                ME.life(21),
            ]),
    ];
}
