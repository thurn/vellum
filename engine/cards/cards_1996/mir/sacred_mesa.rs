// Generated from the card store by `just card header`: notes go below the end marker.
//! Sacred Mesa {2}{W}
//! Enchantment
//!
//! At the beginning of your upkeep, sacrifice this enchantment unless you sacrifice a Pegasus.
//! {1}{W}: Create a 1/1 white Pegasus creature token with flying.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Sacred Mesa
static PEGASUS: CardDef = Token::PegasusToken.keywords(Keywords::FLYING).card();

pub static CARD: CardDef = Printed::SacredMesa
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You)).effect(&unless(
            &sacrifice(this()),
            you(),
            Cost::of_parts(&[CostPart::sacrifice(Filter::Subtype(Subtype::Pegasus))]),
        )),
        Ability::activated(Cost::mana(mana("{1}{W}"))).effect(&create_tokens(you(), &PEGASUS, 1)),
    ])
    .card()
    .creating(&[&PEGASUS]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
