// Generated from the card store by `just card header`: notes go below the end marker.
//! Selesnya Charm {G}{W}
//! Instant
//!
//! Choose one —
//! • Target creature gets +2/+2 and gains trample until end of turn.
//! • Exile target creature with power 5 or greater.
//! • Create a 2/2 white Knight creature token with vigilance.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

// Token printings as made by: Aryel, Knight of Windgrace
static KNIGHT: CardDef = Token::KnightToken.keywords(Keywords::VIGILANCE).card();

pub static CARD: CardDef = Printed::SelesnyaCharm
    .abilities(&[Ability::modal(&Modal::choose_one(&[
        Mode::new(
            &modify(
                target(),
                &[
                    Modification::ModifyPt(2, 2),
                    Modification::AddKeywords(Keywords::TRAMPLE),
                ],
                Duration::EndOfTurn,
            ),
            &[TargetSpec::creature()],
        ),
        Mode::new(
            &exile(target()),
            &[TargetSpec::permanent(Filter::All(&[
                creature(),
                power_at_least(5),
            ]))],
        ),
        Mode::new(&create_tokens(you(), &KNIGHT, 1), &[]),
    ]))])
    .card()
    .creating(&[&KNIGHT]);
