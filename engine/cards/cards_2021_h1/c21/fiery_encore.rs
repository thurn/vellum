// Generated from the card store by `just card header`: notes go below the end marker.
//! Fiery Encore {4}{R}
//! Sorcery
//!
//! Discard a card, then draw a card. When you discard a nonland card this way, Fiery Encore deals
//! damage equal to that card's mana value to target creature or planeswalker.
//! Storm (When you cast this spell, copy it for each spell cast before it this turn.)
// End of the generated card header.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FieryEncore
    .abilities(&[
        Ability::spell().effect(&sequence(&[
            discard(you(), 1),
            draw(you(), 1),
            reflexive_carrying(
                Condition::Is(Objects::Discarded, Filter::Not(&Filter::Types(Types::LAND))),
                1,
                &Amount::ManaValue(Objects::Discarded),
            ),
        ])),
        Ability::triggered(&Trigger::REFLEXIVE)
            .target(&TargetSpec::permanent(Filter::Types(
                Types::CREATURE.union(Types::PLANESWALKER),
            )))
            .effect(&Effect::DealDamage {
                to: Recipients::Permanents(target()),
                amount: Amount::Carried,
            }),
        Ability::storm(),
    ])
    .card();
