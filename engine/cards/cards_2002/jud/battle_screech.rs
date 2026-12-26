// Generated from the card store by `just card header`: notes go below the end marker.
//! Battle Screech {2}{W}{W}
//! Sorcery
//!
//! Create two 1/1 white Bird creature tokens with flying.
//! Flashback—Tap three untapped white creatures you control. (You may cast this card from your
//! graveyard for its flashback cost. Then exile it.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

// Token printings as made by: Battle Screech
static BIRD: CardDef = Token::BirdToken.keywords(Keywords::FLYING).card();

pub static CARD: CardDef = Printed::BattleScreech
    .abilities(&[Ability::spell().effect(&create_tokens(you(), &BIRD, 2))])
    .casting(&[CastingOption::Flashback {
        cost: ManaCost::NONE,
        parts: &[CostPart::tap_n(
            Filter::All(&[creature(), Filter::Colors(Colors::WHITE)]),
            3,
        )],
    }])
    .card()
    .creating(&[&BIRD]);
