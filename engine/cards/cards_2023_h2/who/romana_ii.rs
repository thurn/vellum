// Generated from the card store by `just card header`: notes go below the end marker.
//! Romana II {3}{W}
//! Legendary Creature — Time Lord Scientist, 3/3
//!
//! Vigilance
//! {1}, {T}: Create a tapped token that's a copy of target token that entered this turn.
//! Doctor's companion (You can have two commanders if the other is the Doctor.)
// End of the generated card header.
// Provisional (no-oracle, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RomanaIi
    .keywords(Keywords::VIGILANCE)
    .abilities(&[
        Ability::activated(Cost::of(mana("{1}"), &[CostPart::TAP]))
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[Filter::Token, Filter::EnteredThisTurn]),
            ))
            .effect(&create_copies_arriving(
                you(),
                target(),
                Amount::Fixed(1),
                None,
                &Arrival::TAPPED,
            )),
        Ability::commander_keyword(CommanderKeyword::DoctorsCompanion),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[Scenario::setup()
        .titled("Romana II copies a token created this turn")
        .interaction(&[Card::RaiseTheAlarm])
        .hand(P0, &[Card::RaiseTheAlarm])
        .battlefield(
            P0,
            &[Card::RomanaIi, Card::Plains, Card::Plains, Card::Plains],
        )
        .actions(&[
            ME.casts(Card::RaiseTheAlarm),
            Resolve,
            ME.activates(Card::RomanaIi, 0),
            Resolve,
            ME.controls(Token::SoldierToken.name, 3),
        ])];
}
