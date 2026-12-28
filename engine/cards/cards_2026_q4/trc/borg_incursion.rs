// Generated from the card store by `just card header`: notes go below the end marker.
//! Borg Incursion {2}{W}
//! Instant
//!
//! Create two 1/1 colorless Borg artifact creature tokens, then artifact creatures you control gain
//! protection from the color of your choice until end of turn. (They can't be blocked, targeted,
//! dealt damage, enchanted, or equipped by anything of that color.)
// End of the generated card header.
// Provisional (proof, no-oracle, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static BORG: CardDef = Token::BorgToken.card();

pub static CARD: CardDef = Printed::BorgIncursion
    .abilities(&[Ability::spell().effect(&sequence(&[
        create_tokens(you(), &BORG, 2),
        modify(
            permanents(Filter::All(&[
                Filter::Types(Types::ARTIFACT),
                Filter::Types(Types::CREATURE),
                yours(),
            ])),
            &[Modification::AddProtection(Protection::ChosenColor)],
            Duration::EndOfTurn,
        ),
    ]))])
    .card()
    .creating(&[&BORG]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("Borg Incursion gives the new Borg protection")
                .hand(P0, &[Card::BorgIncursion])
                .battlefield(P0, &[Card::Plains, Card::Plains, Card::Plains])
                .actions(&[
                    ME.casts(Card::BorgIncursion),
                    Resolve,
                    ME.chooses_color(Colors::GREEN),
                    ME.controls(Token::BorgToken.name, 2),
                ]),
        ];
}
