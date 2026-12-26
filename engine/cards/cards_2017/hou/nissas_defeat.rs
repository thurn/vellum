// Generated from the card store by `just card header`: notes go below the end marker.
//! Nissa's Defeat {2}{G}
//! Sorcery
//!
//! Destroy target Forest, green enchantment, or green planeswalker. If that permanent was a Nissa
//! planeswalker, draw a card.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::NissasDefeat
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::AnyOf(&[
                Filter::Subtype(Subtype::Forest),
                Filter::All(&[
                    Filter::Types(Types::ENCHANTMENT),
                    Filter::Colors(Colors::GREEN),
                ]),
                Filter::All(&[
                    Filter::Types(Types::PLANESWALKER),
                    Filter::Colors(Colors::GREEN),
                ]),
            ]),
        ))
        .effect(&if_else(
            Condition::Is(
                target(),
                Filter::All(&[
                    Filter::Subtype(Subtype::Nissa),
                    Filter::Types(Types::PLANESWALKER),
                ]),
            ),
            &sequence(&[destroy(target()), draw(you(), 1)]),
            &destroy(target()),
        ))])
    .wordings(&[Wording::of(0).refers(&[(0, Reference::That(ReferenceNoun::Permanent))])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
