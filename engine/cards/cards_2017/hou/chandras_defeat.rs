// Generated from the card store by `just card header`: notes go below the end marker.
//! Chandra's Defeat {R}
//! Instant
//!
//! Chandra's Defeat deals 5 damage to target red creature or red planeswalker. If that permanent is
//! a Chandra planeswalker, you may discard a card. If you do, draw a card.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::SpecIx;

pub static CARD: CardDef = Printed::ChandrasDefeat
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::AnyOf(&[
                Filter::All(&[Filter::Types(Types::CREATURE), Filter::Colors(Colors::RED)]),
                Filter::All(&[
                    Filter::Types(Types::PLANESWALKER),
                    Filter::Colors(Colors::RED),
                ]),
            ]),
        ))
        .effect(&sequence(&[
            Effect::DealDamage {
                to: Recipients::Permanents(target()),
                amount: Amount::Fixed(5),
            },
            if_then(
                Condition::Is(
                    Objects::Target(SpecIx::new(0)),
                    Filter::All(&[
                        Filter::Subtype(Subtype::Chandra),
                        Filter::Types(Types::PLANESWALKER),
                    ]),
                ),
                &sequence(&[
                    may(you(), &discard(you(), 1)),
                    if_then(Condition::Did, &draw(you(), 1)),
                ]),
            ),
        ]))])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::That(ReferenceNoun::Permanent))])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
