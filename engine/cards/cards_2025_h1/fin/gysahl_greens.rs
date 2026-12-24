// Generated from the card store by `just card header`: notes go below the end marker.
//! Gysahl Greens {1}{G}
//! Sorcery
//!
//! Create a 2/2 green Bird creature token with "Whenever a land you control enters, this token gets
//! +1/+0 until end of turn."
//! Flashback {6}{G} (You may cast this card from your graveyard for its flashback cost. Then exile
//! it.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

// Token printings as made by: Gysahl Greens
static BIRD: CardDef = Token::BirdTokenG
    .abilities(&[Ability::triggered(&Trigger::of(
        TriggerEvent::Enters,
        vellum_card::Subject::A(Filter::All(&[land(), yours()])),
    ))
    .effect(&modify(
        this(),
        &[Modification::ModifyPt(1, 0)],
        Duration::EndOfTurn,
    ))])
    .card();

pub static CARD: CardDef = Printed::GysahlGreens
    .abilities(&[Ability::spell().effect(&create_tokens(you(), &BIRD, 1))])
    .casting(&[CastingOption::Flashback {
        cost: mana("{6}{G}"),
        parts: &[],
    }])
    .card()
    .creating(&[&BIRD]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
