// Generated from the card store by `just card header`: notes go below the end marker.
//! Spell Snuff {1}{U}{U}
//! Instant
//!
//! Counter target spell.
//! Fateful hour — If you have 5 or less life, draw a card.
// End of the generated card header.
// Provisional (unread a78c4b69d824, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SpellSnuff
    .abilities(&[Ability::spell()
        .target(&TargetSpec::spell())
        .effect(&sequence(&[
            counter(target()),
            if_then(
                Condition::Compare(
                    Amount::Life(Players::You),
                    Comparison::AtMost,
                    Amount::Fixed(5),
                ),
                &draw(you(), 1),
            ),
        ]))])
    .flavor_words(&[FlavorWord::last(0, "Fateful hour")])
    .card();
