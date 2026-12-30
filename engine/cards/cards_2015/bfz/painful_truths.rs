// Generated from the card store by `just card header`: notes go below the end marker.
//! Painful Truths {2}{B}
//! Sorcery
//!
//! Converge — You draw X cards and lose X life, where X is the number of colors of mana spent to
//! cast this spell.
// End of the generated card header.
// Provisional (unread 3d980c6eb191, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PainfulTruths
    .abilities(&[Ability::spell().where_x().effect(&sequence(&[
        Effect::Draw {
            player: you(),
            count: Amount::Paid(PaidAmount::ColorsSpent),
        },
        Effect::LoseLife {
            player: you(),
            amount: Amount::Paid(PaidAmount::ColorsSpent),
        },
    ]))])
    .wordings(&[Wording::of(0).joined(&[Join::And])])
    .flavor_words(&[FlavorWord::new(0, "Converge")])
    .card();
