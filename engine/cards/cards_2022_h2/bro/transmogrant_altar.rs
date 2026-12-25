// Generated from the card store by `just card header`: notes go below the end marker.
//! Transmogrant Altar {3}
//! Artifact
//!
//! {B}, {T}, Sacrifice a creature: Add {C}{C}{C}.
//! {2}, {T}, Sacrifice a creature: Create a 3/3 colorless Zombie artifact creature token. Activate
//! only as a sorcery.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Transmogrant Altar
static ZOMBIE: CardDef = Token::ZombieTokenC.card();

pub static CARD: CardDef = Printed::TransmograntAltar
    .abilities(&[
        Ability::mana(
            Cost::of(
                mana("{B}"),
                &[
                    CostPart::TAP,
                    CostPart::sacrifice(Filter::Types(Types::CREATURE)),
                ],
            ),
            ManaSet::of(ManaColor::Colorless, 3),
        ),
        Ability::activated(Cost::of(
            mana("{2}"),
            &[
                CostPart::TAP,
                CostPart::sacrifice(Filter::Types(Types::CREATURE)),
            ],
        ))
        .as_a_sorcery()
        .effect(&create_tokens(you(), &ZOMBIE, 1)),
    ])
    .card()
    .creating(&[&ZOMBIE]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
