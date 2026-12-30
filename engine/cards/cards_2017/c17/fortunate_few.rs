// Generated from the card store by `just card header`: notes go below the end marker.
//! Fortunate Few {3}{W}{W}
//! Sorcery
//!
//! Choose a nonland permanent you don't control, then each other player chooses a nonland permanent
//! they don't control that hasn't been chosen this way. Destroy all other nonland permanents.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FortunateFew
    .abilities(&[Ability::spell().effect(&sequence(&[
        Effect::Choice(ChoiceEffect::EachChoosesUnchosenOfOthers(nonland())),
        destroy(except_those(&permanents(nonland()))),
    ]))])
    .card();
