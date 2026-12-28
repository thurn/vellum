// Generated from the card store by `just card header`: notes go below the end marker.
//! Seed Spark {3}{W}
//! Instant
//!
//! Destroy target artifact or enchantment. If {G} was spent to cast this spell, create two 1/1
//! green Saproling creature tokens.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Seed Spark
static SAPROLING: CardDef = Token::SaprolingToken.card();

pub static CARD: CardDef = Printed::SeedSpark
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::AnyOf(&[
                Filter::Types(Types::ARTIFACT),
                Filter::Types(Types::ENCHANTMENT),
            ]),
        ))
        .effect(&sequence(&[
            destroy(target()),
            if_then(
                Condition::SpentMana(mana("{G}")),
                &create_tokens(you(), &SAPROLING, 2),
            ),
        ]))])
    .card()
    .creating(&[&SAPROLING]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
