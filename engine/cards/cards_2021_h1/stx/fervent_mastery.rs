// Generated from the card store by `just card header`: notes go below the end marker.
//! Fervent Mastery {3}{R}{R}
//! Sorcery
//!
//! You may pay {2}{R}{R} rather than pay this spell's mana cost.
//! If the {2}{R}{R} cost was paid, an opponent discards any number of cards, then draws that many
//! cards.
//! Search your library for up to three cards, put them into your hand, shuffle, then discard three
//! cards at random.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FerventMastery
    .abilities(&[Ability::spell().effect(&sequence(&[
        if_then(
            Condition::Paid(CastingKind::Alternative),
            &sequence(&[
                choose_value(you(), ChosenKind::Opponent),
                discard_up_to(Players::Chosen, 255),
                Effect::Draw {
                    player: Players::Chosen,
                    count: Amount::ThatMany,
                },
            ]),
        ),
        Effect::Search {
            player: you(),
            filter: Filter::Any,
            count: Amount::Fixed(3),
            found: Found::ToHand,
        },
        discard_at_random(you(), Amount::Fixed(3)),
    ]))])
    .casting(&[CastingOption::alternative(mana("{2}{R}{R}"), &[])])
    .card();
