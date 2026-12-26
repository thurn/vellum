// Generated from the card store by `just card header`: notes go below the end marker.
//! Silver Bolt {1}
//! Artifact
//!
//! {3}, {T}, Sacrifice this artifact: It deals 3 damage to target creature. If a Werewolf is dealt
//! damage this way, destroy it.
// End of the generated card header.

use crate::prelude::*;
use vellum_card::SpecIx;
pub static CARD: CardDef = Printed::SilverBolt
    .abilities(&[Ability::activated(Cost::of(
        mana("{3}"),
        &[CostPart::TAP, CostPart::SACRIFICE],
    ))
    .target(&TargetSpec::creature())
    .effect(&sequence(&[
        Effect::DealDamage {
            to: Recipients::target(SpecIx::new(0)),
            amount: Amount::Fixed(3),
        },
        if_then(
            Condition::Is(
                Objects::Target(SpecIx::new(0)),
                Filter::All(&[
                    Filter::Subtype(Subtype::Werewolf),
                    Filter::DealtDamageByThisThisTurn,
                ]),
            ),
            &destroy(target()),
        ),
    ]))])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::It)])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
