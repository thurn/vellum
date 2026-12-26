// Generated from the card store by `just card header`: notes go below the end marker.
//! Silver Bolt {1}
//! Artifact
//!
//! {3}, {T}, Sacrifice this artifact: It deals 3 damage to target creature. If a Werewolf is dealt
//! damage this way, destroy it.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
pub static CARD: CardDef = Printed::SilverBolt
    .abilities(&[
        Ability::activated(Cost::of(mana("{3}"), &[CostPart::TAP, CostPart::SACRIFICE]))
            .target(&TargetSpec::creature())
            .effect(&sequence(&[
                Effect::DealDamage {
                    to: Recipients::Permanents(target()),
                    amount: Amount::Fixed(3),
                },
                if_then(
                    Condition::Is(Objects::Those, Filter::Subtype(Subtype::Werewolf)),
                    &destroy(Objects::Those),
                ),
            ])),
    ])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::It)])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
