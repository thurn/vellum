// Generated from the card store by `just card header`: notes go below the end marker.
//! Ingenious Mastery {X}{2}{U}
//! Sorcery
//!
//! You may pay {2}{U} rather than pay this spell's mana cost.
//! If the {2}{U} cost was paid, you draw three cards, then an opponent creates two Treasure tokens
//! and they scry 2. If that cost wasn't paid, you draw X cards.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::TREASURE;

pub static CARD: CardDef = Printed::IngeniousMastery
    .abilities(&[Ability::spell().effect(&if_else(
        Condition::Paid(CastingKind::Alternative),
        &sequence(&[
            draw(you(), 3),
            choose_value(you(), ChosenKind::Opponent),
            create_tokens(Players::Chosen, &TREASURE, 2),
            scry(Players::Chosen, 2),
        ]),
        &Effect::Draw {
            player: you(),
            count: Amount::X,
        },
    ))])
    .casting(&[CastingOption::alternative(mana("{2}{U}"), &[])])
    .card()
    .creating(&[&TREASURE]);
