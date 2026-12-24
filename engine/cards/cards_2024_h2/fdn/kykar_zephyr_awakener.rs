// Generated from the card store by `just card header`: notes go below the end marker.
//! Kykar, Zephyr Awakener {2}{W}{U}
//! Legendary Creature — Bird Wizard, 3/4
//!
//! Flying
//! Whenever you cast a noncreature spell, choose one —
//! • Exile another target creature you control. Return that card to the battlefield under its
//! owner's control at the beginning of the next end step.
//! • Create a 1/1 white Spirit creature token with flying.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Kykar, Zephyr Awakener
static SPIRIT: CardDef = Token::SpiritTokenW11.keywords(Keywords::FLYING).card();

static MODES: Modal = Modal::choose_one(&[
    Mode::new(
        &sequence(&[exile(target()), delay_with(1, those())]),
        &[TargetSpec::permanent(creature_you_control()).other()],
    ),
    Mode::new(&create_tokens(you(), &SPIRIT, 1), &[]),
]);

pub static CARD: CardDef = Printed::KykarZephyrAwakener
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::triggered(&Trigger::casts(Players::You, noncreature())).choosing(&MODES),
        Ability::triggered(&Trigger::step(TurnStep::End, Players::EachPlayer).next())
            .effect(&return_to_battlefield(carried_object())),
    ])
    .card()
    .creating(&[&SPIRIT]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
