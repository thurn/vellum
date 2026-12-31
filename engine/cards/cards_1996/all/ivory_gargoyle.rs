// Generated from the card store by `just card header`: notes go below the end marker.
//! Ivory Gargoyle {4}{W}
//! Creature — Gargoyle, 2/2
//!
//! Flying
//! When this creature dies, return it to the battlefield under its owner's control at the beginning
//! of the next end step and you skip your next draw step.
//! {4}{W}: Exile this creature.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const SKIP_DRAW_STEP: KeywordEffect = KeywordEffect::NextTime(NextTime::SkipDrawStep(you()));

/// The delayed ability is ability 1. It carries this card from the graveyard across the delay, and
/// skips the draw step even if the card has left the graveyard by then ([CR 603.7c]).
///
/// [CR 603.7c]: https://yawgatog.com/resources/magic-rules/#R6037c
pub static CARD: CardDef = Printed::IvoryGargoyle
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::triggered(&Trigger::DIES).effect(&delay_with(1, this_card_in_graveyard())),
        Ability::triggered(&Trigger::step(TurnStep::End, Players::EachPlayer).next()).effect(
            &sequence(&[
                return_to_battlefield(carried_object()),
                Effect::Keyword(&SKIP_DRAW_STEP),
            ]),
        ),
        Ability::activated(Cost::mana(mana("{4}{W}"))).effect(&exile(this())),
    ])
    .wordings(&[Wording::of(1).joined(&[Join::And])])
    .card();
