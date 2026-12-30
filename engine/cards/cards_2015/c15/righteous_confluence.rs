// Generated from the card store by `just card header`: notes go below the end marker.
//! Righteous Confluence {3}{W}{W}
//! Sorcery
//!
//! Choose three. You may choose the same mode more than once.
//! • Create a 2/2 white Knight creature token with vigilance.
//! • Exile target enchantment.
//! • You gain 5 life.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
static KNIGHT: CardDef = Token::KnightToken.keywords(Keywords::VIGILANCE).card();

pub static CARD: CardDef = Printed::RighteousConfluence
    .abilities(&[Ability::modal(
        &Modal::choose(
            ModeCount::exactly(3),
            &[
                Mode::new(&create_tokens(you(), &KNIGHT, 1), &[]),
                Mode::new(
                    &exile(target()),
                    &[TargetSpec::permanent(Filter::Types(Types::ENCHANTMENT))],
                ),
                Mode::new(&gain_life(you(), 5), &[]),
            ],
        )
        .repeating(),
    )])
    .card()
    .creating(&[&KNIGHT]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
