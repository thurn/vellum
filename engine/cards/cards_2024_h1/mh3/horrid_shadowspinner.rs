// Generated from the card store by `just card header`: notes go below the end marker.
//! Horrid Shadowspinner {1}{U}{B}
//! Creature — Horror, 2/3
//!
//! Lifelink
//! Whenever this creature attacks, you may draw cards equal to its power. If you do, discard that
//! many cards.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::HorridShadowspinner
    .keywords(Keywords::LIFELINK)
    .abilities(&[whenever_attacks(&sequence(&[
        may(
            you(),
            &Effect::Draw {
                player: you(),
                count: Amount::Power(Objects::This),
            },
        ),
        if_then(
            Condition::Did,
            &Effect::Discard {
                player: you(),
                count: Amount::ThatMany,
            },
        ),
    ]))])
    .card();
