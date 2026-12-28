// Generated from the card store by `just card header`: notes go below the end marker.
//! Retraced Image {U}
//! Sorcery
//!
//! Reveal a card in your hand, then put that card onto the battlefield if it has the same name as a
//! permanent.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const NAMED_AS_A_PERMANENT: Condition = Condition::Is(
    Objects::Those,
    Filter::SameNameAs(&permanents(Filter::Any)),
);

pub static CARD: CardDef = Printed::RetracedImage
    .abilities(&[Ability::spell().effect(&sequence(&[
        choose(
            you(),
            cards_in(Zone::Hand, &you(), Filter::Any),
            Prompt::new(Purpose::Choose).most(1),
        ),
        reveal(those()),
        if_then(
            NAMED_AS_A_PERMANENT,
            &put_onto_battlefield(&onto_battlefield(those())),
        ),
    ]))])
    .card();
