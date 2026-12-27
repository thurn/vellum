// Generated from the card store by `just card header`: notes go below the end marker.
//! Ooze Garden {1}{G}
//! Enchantment
//!
//! {1}{G}, Sacrifice a non-Ooze creature: Create an X/X green Ooze creature token, where X is the
//! sacrificed creature's power. Activate only as a sorcery.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Ooze Garden
use vellum_card::SizedTokens;
static OOZE: CardDef = Token::OozeToken.abilities(&[Ability::sized_by_x()]).card();
static SIZED_OOZE: SizedTokens = SizedTokens {
    player: you(),
    token: &OOZE,
    count: Amount::Fixed(1),
    size: Amount::Power(Objects::Paid(CostAction::Sacrifice)),
};

pub static CARD: CardDef = Printed::OozeGarden
    .abilities(&[Ability::activated(Cost::of(
        mana("{1}{G}"),
        &[CostPart::sacrifice(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Not(&Filter::Subtype(Subtype::Ooze)),
        ]))],
    ))
    .as_a_sorcery()
    .where_x()
    .effect(&Effect::CreateSizedTokens(&SIZED_OOZE))])
    .card()
    .creating(&[&OOZE]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
