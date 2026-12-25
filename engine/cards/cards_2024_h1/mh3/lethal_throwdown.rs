// Generated from the card store by `just card header`: notes go below the end marker.
//! Lethal Throwdown {B}
//! Sorcery
//!
//! As an additional cost to cast this spell, sacrifice a creature or sacrifice a modified creature.
//! (Equipment, Auras you control, and counters are modifications.)
//! Destroy target creature or planeswalker. If the modified creature was sacrificed, draw a card.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

// The second way the text gives, a modified creature, pays with a creature the first way
// already takes, so there is one cost and no choice between two.
pub static CARD: CardDef = Printed::LethalThrowdown
    .additional_cost(&[CostPart::sacrifice(Filter::Types(Types::CREATURE))])
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::AnyOf(&[
                Filter::Types(Types::CREATURE),
                Filter::Types(Types::PLANESWALKER),
            ]),
        ))
        .effect(&sequence(&[
            destroy(target()),
            if_then(
                Condition::Is(Objects::Paid(CostAction::Sacrifice), Filter::Modified),
                &draw(you(), 1),
            ),
        ]))])
    .card();
