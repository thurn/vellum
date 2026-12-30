// Generated from the card store by `just card header`: notes go below the end marker.
//! Reverent Mantra {3}{W}
//! Instant
//!
//! You may exile a white card from your hand rather than pay this spell's mana cost.
//! Choose a color. All creatures gain protection from the chosen color until end of turn.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ReverentMantra
    .abilities(&[Ability::spell().effect(&sequence(&[
        choose_value(you(), ChosenKind::Color),
        modify(
            permanents(Filter::Types(Types::CREATURE)),
            &[Modification::AddProtection(Protection::ChosenColor)],
            Duration::EndOfTurn,
        ),
    ]))])
    .casting(&[CastingOption::alternative(
        ManaCost::NONE,
        &[CostPart::exile(
            1,
            Zone::Hand,
            Filter::Colors(Colors::WHITE),
        )],
    )])
    .card();
