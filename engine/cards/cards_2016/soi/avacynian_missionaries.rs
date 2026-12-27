// Generated from the card store by `just card header`: notes go below the end marker.
//! Avacynian Missionaries {3}{W}
//! Creature — Human Cleric, 3/3
//!
//! At the beginning of your end step, if this creature is equipped, transform it.
//!
//! Lunarch Inquisitors
//! Creature — Human Cleric, 4/4
//!
//! When this creature transforms into Lunarch Inquisitors, you may exile another target creature
//! until this creature leaves the battlefield.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = card_with_shape(
    Card::AvacynianMissionaries,
    PrintedShape::AvacynianMissionaries,
    &[
        Printed::AvacynianMissionaries.abilities(&[Ability::triggered(&Trigger::step(
            TurnStep::End,
            Players::You,
        ))
        .only_if(&Condition::Is(Objects::This, Filter::Equipped))
        .effect(&transform(this()))]),
        Printed::LunarchInquisitors
            .abilities(&[Ability::triggered(&Trigger::of(
                TriggerEvent::Transforms,
                vellum_card::Subject::This,
            ))
            .target(&TargetSpec::creature().other())
            .effect(&may(you(), &exile_until_this_leaves(target())))])
            .wordings(&[Wording::of(0).refers(&[(1, Reference::Name)])]),
    ],
);
