// Generated from the card store by `just card header`: notes go below the end marker.
//! Transcendent Archaic {7}
//! Creature — Avatar, 6/6
//!
//! Vigilance
//! Converge — When this creature enters, you may draw X cards, where X is the number of colors of
//! mana spent to cast this spell. If you draw one or more cards this way, discard two cards.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TranscendentArchaic
    .keywords(Keywords::VIGILANCE)
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .where_x()
        .effect(&sequence(&[
            may(
                you(),
                &Effect::Draw {
                    player: you(),
                    count: Amount::Paid(PaidAmount::ColorsSpent),
                },
            ),
            if_then(
                Condition::Compare(Amount::ThatMany, Comparison::AtLeast, Amount::Fixed(1)),
                &discard(you(), 2),
            ),
        ]))])
    .flavor_words(&[FlavorWord::new(0, "Converge")])
    .card();
