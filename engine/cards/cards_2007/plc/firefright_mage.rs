// Generated from the card store by `just card header`: notes go below the end marker.
//! Firefright Mage {R}
//! Creature — Goblin Spellshaper, 1/1
//!
//! {1}{R}, {T}, Discard a card: Target creature can't be blocked this turn except by artifact
//! creatures and/or red creatures.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FirefrightMage
    .abilities(&[Ability::activated(Cost::of(
        mana("{1}{R}"),
        &[CostPart::TAP, CostPart::discard(Filter::Any)],
    ))
    .target(&TargetSpec::creature())
    .effect(&change_rule(
        &blocked_by(
            target(),
            BlockedBy::OnlyMatching(&Filter::AnyOf(&[
                Filter::All(&[
                    Filter::Types(Types::ARTIFACT),
                    Filter::Types(Types::CREATURE),
                ]),
                Filter::All(&[Filter::Colors(Colors::RED), Filter::Types(Types::CREATURE)]),
            ])),
        ),
        Duration::EndOfTurn,
    ))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
