// Generated from the card store by `just card header`: notes go below the end marker.
//! Parting Gust {W}{W}
//! Instant
//!
//! Gift a tapped Fish (You may promise an opponent a gift as you cast this spell. If you do, they
//! create a tapped 1/1 blue Fish creature token before its other effects.)
//! Exile target nontoken creature. If the gift wasn't promised, return that card to the battlefield
//! under its owner's control with a +1/+1 counter on it at the beginning of the next end step.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::{FISH, GIFT_A_TAPPED_FISH};

pub static CARD: CardDef = Printed::PartingGust
    .abilities(&[
        Ability::spell()
            .target(&TargetSpec::permanent(Filter::All(&[
                creature(),
                nontoken(),
            ])))
            .effect(&sequence(&[
                Effect::gift_promised(&GIFT_A_TAPPED_FISH),
                exile(target()),
                if_then(
                    Condition::Not(&Condition::Paid(CastingKind::Gift)),
                    &delay_with(1, those()),
                ),
            ])),
        Ability::triggered(&Trigger::step(TurnStep::End, Players::EachPlayer).next()).effect(
            &put_onto_battlefield(&PutOnto {
                objects: carried_object(),
                under: None,
                tapped: false,
                linked: false,
                attacking: None,
                attacking_if: None,
                counters_if: None,
                counters: &[(CounterKind::PlusOne, Amount::Fixed(1))],
                changed: &[],
            }),
        ),
    ])
    .casting(&[CastingOption::Gift])
    .card()
    .creating(&[&FISH]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
