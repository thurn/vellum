// Generated from the card store by `just card header`: notes go below the end marker.
//! Midsummer Revel {3}{G}{G}
//! Enchantment
//!
//! At the beginning of your upkeep, you may put a verse counter on this enchantment.
//! {G}, Sacrifice this enchantment: Create X 3/3 green Beast creature tokens, where X is the number
//! of verse counters on this enchantment.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

// Token printings as made by: Midsummer Revel
static BEAST: CardDef = Token::BeastToken.card();

pub static CARD: CardDef = Printed::MidsummerRevel
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You))
            .effect(&may(you(), &add_counters(this(), CounterKind::Verse, 1))),
        Ability::activated(Cost::of(mana("{G}"), &[CostPart::SACRIFICE]))
            .where_x()
            .effect(&create_tokens_arriving(
                you(),
                &BEAST,
                Amount::Counters(Objects::This, CounterKind::Verse),
                Arrival::NONE,
            )),
    ])
    .wordings(&[Wording::of(1).refers(&[(1, Reference::Name)])])
    .card()
    .creating(&[&BEAST]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
