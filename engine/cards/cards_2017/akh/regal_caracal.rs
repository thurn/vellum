// Generated from the card store by `just card header`: notes go below the end marker.
//! Regal Caracal {3}{W}{W}
//! Creature — Cat, 3/3
//!
//! Other Cats you control get +1/+1 and have lifelink. (Damage dealt by those creatures also causes
//! you to gain that much life.)
//! When this creature enters, create two 1/1 white Cat creature tokens with lifelink.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Regal Caracal
static CAT: CardDef = Token::CatToken.keywords(Keywords::LIFELINK).card();

pub static CARD: CardDef = Printed::RegalCaracal
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::Other(&permanents(Filter::All(&[
                Filter::Whose(&Players::You),
                Filter::Subtype(Subtype::Cat),
            ]))),
            condition: None,
            modifications: &[
                Modification::ModifyPt(1, 1),
                Modification::AddKeywords(Keywords::LIFELINK),
            ],
        }),
        when_enters(&create_tokens(you(), &CAT, 2)),
    ])
    .card()
    .creating(&[&CAT]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
