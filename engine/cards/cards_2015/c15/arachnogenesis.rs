// Generated from the card store by `just card header`: notes go below the end marker.
//! Arachnogenesis {2}{G}
//! Instant
//!
//! Create X 1/2 green Spider creature tokens with reach, where X is the number of creatures
//! attacking you. Prevent all combat damage that would be dealt this turn by non-Spider creatures.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

// Token printings as made by: Arachnogenesis
static SPIDER: CardDef = Token::SpiderToken.keywords(Keywords::REACH).card();

pub static CARD: CardDef = Printed::Arachnogenesis
    .abilities(&[Ability::spell().where_x().effect(&sequence(&[
        create_tokens_arriving(
            you(),
            &SPIDER,
            Amount::Count(&permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::AttackingPlayer(&Players::You),
            ]))),
            Arrival::NONE,
        ),
        prevent_all_combat_damage(
            permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Not(&Filter::Subtype(Subtype::Spider)),
            ])),
            PreventSide::By,
        ),
    ]))])
    .card()
    .creating(&[&SPIDER]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
