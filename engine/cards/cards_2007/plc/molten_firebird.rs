// Generated from the card store by `just card header`: notes go below the end marker.
//! Molten Firebird {4}{R}
//! Creature — Phoenix, 2/2
//!
//! Flying
//! When this creature dies, return it to the battlefield under its owner's control at the beginning
//! of the next end step and you skip your next draw step.
//! {4}{R}: Exile this creature.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const SKIP_DRAW_STEP: KeywordEffect = KeywordEffect::NextTime(NextTime::SkipDrawStep(you()));

/// The delayed ability is ability 1. It carries this card from the graveyard across the delay
/// and performs both the return and the draw-step skip together, so the controller when it died
/// skips their next draw step even if the card left the graveyard or returned under its owner's
/// control instead ([CR 603.7c]).
///
/// [CR 603.7c]: https://yawgatog.com/resources/magic-rules/#R6037c
pub static CARD: CardDef = Printed::MoltenFirebird
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::triggered(&Trigger::DIES).effect(&delay_with(1, this_card_in_graveyard())),
        Ability::triggered(&Trigger::step(TurnStep::End, Players::EachPlayer).next()).effect(
            &sequence(&[
                return_to_battlefield(carried_object()),
                Effect::Keyword(&SKIP_DRAW_STEP),
            ]),
        ),
        Ability::activated(Cost::mana(mana("{4}{R}"))).effect(&exile(this())),
    ])
    .wordings(&[Wording::of(1).joined(&[Join::And])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
