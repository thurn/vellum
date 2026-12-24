// Generated from the card store by `just card header`: notes go below the end marker.
//! Felidar Retreat {3}{W}
//! Enchantment
//!
//! Landfall — Whenever a land you control enters, choose one —
//! • Create a 2/2 white Cat Beast creature token.
//! • Put a +1/+1 counter on each creature you control. Those creatures gain vigilance until end of
//! turn.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static CAT_BEAST: CardDef = Token::CatBeastToken.card();

static LANDFALL: Trigger = Trigger::of(
    TriggerEvent::Enters,
    vellum_card::Subject::A(Filter::All(&[land(), yours()])),
);

static MODES: Modal = Modal::choose_one(&[
    Mode::new(&create_tokens(you(), &CAT_BEAST, 1), &[]),
    Mode::new(
        &sequence(&[
            add_counters(permanents(creature_you_control()), CounterKind::PlusOne, 1),
            modify(
                those(),
                &[Modification::AddKeywords(Keywords::VIGILANCE)],
                Duration::EndOfTurn,
            ),
        ]),
        &[],
    ),
]);

pub static CARD: CardDef = Printed::FelidarRetreat
    .abilities(&[Ability::triggered(&LANDFALL).choosing(&MODES).landfall()])
    .card()
    .creating(&[&CAT_BEAST]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
