// Generated from the card store by `just card header`: notes go below the end marker.
//! Unexpected Results {2}{G}{U}
//! Sorcery
//!
//! Shuffle your library, then reveal the top card. If it's a nonland card, you may cast it without
//! paying its mana cost. If it's a land card, you may put it onto the battlefield and return
//! Unexpected Results to its owner's hand.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::UnexpectedResults
    .abilities(&[Ability::spell().effect(&sequence(&[
        shuffle(you()),
        Effect::Reveal(top_of_library(&Players::You, 1)),
        if_then(
            Condition::Is(those(), nonland()),
            &may_cast_free(you(), those()),
        ),
        if_then(
            Condition::Is(those(), land()),
            &may(
                you(),
                &sequence(&[
                    put_onto_battlefield(&onto_battlefield_under(those(), you())),
                    return_to_hand(this()),
                ]),
            ),
        ),
    ]))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
