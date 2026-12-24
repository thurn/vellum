// Generated from the card store by `just card header`: notes go below the end marker.
//! Arahbo, the First Fang {2}{W}
//! Legendary Creature — Cat Avatar, 2/2
//!
//! Other Cats you control get +1/+1.
//! Whenever Arahbo or another nontoken Cat you control enters, create a 1/1 white Cat creature
//! token.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Arahbo, the First Fang
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Enters,
    vellum_card::Subject::ThisOr(Filter::All(&[
        Filter::Subtype(Subtype::Cat),
        Filter::Not(&Filter::Token),
        Filter::Whose(&Players::You),
    ])),
);
static CAT: CardDef = Token::CatToken.card();

pub static CARD: CardDef = Printed::ArahboTheFirstFang
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::Other(&permanents(Filter::All(&[
                Filter::Whose(&Players::You),
                Filter::Subtype(Subtype::Cat),
            ]))),
            condition: None,
            modifications: &[Modification::ModifyPt(1, 1)],
        }),
        Ability::triggered(&TRIGGER_0).effect(&create_tokens(you(), &CAT, 1)),
    ])
    .card()
    .creating(&[&CAT]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
