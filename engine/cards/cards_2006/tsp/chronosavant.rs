// Generated from the card store by `just card header`: notes go below the end marker.
//! Chronosavant {5}{W}
//! Creature — Giant, 5/5
//!
//! {1}{W}: Return this card from your graveyard to the battlefield tapped. You skip your next turn.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::PutOnto;

const SKIP_TURN: KeywordEffect = KeywordEffect::NextTime(NextTime::SkipTurn(you()));

pub static CARD: CardDef = Printed::Chronosavant
    .abilities(&[Ability::activated(Cost::mana(mana("{1}{W}")))
        .in_graveyard()
        .effect(&sequence(&[
            put_onto_battlefield(&PutOnto {
                tapped: true,
                ..onto_battlefield(this())
            }),
            Effect::Keyword(&SKIP_TURN),
        ]))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
