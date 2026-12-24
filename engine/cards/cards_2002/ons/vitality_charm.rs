// Generated from the card store by `just card header`: notes go below the end marker.
//! Vitality Charm {G}
//! Instant
//!
//! Choose one —
//! • Create a 1/1 green Insect creature token.
//! • Target creature gets +1/+1 and gains trample until end of turn.
//! • Regenerate target Beast.
// End of the generated card header.
// Provisional (unread 45bfbd87461b, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Vitality Charm
static INSECT: CardDef = Token::InsectToken.card();

pub static CARD: CardDef = Printed::VitalityCharm
    .abilities(&[Ability::modal(&Modal::choose_one(&[
        Mode::new(&create_tokens(you(), &INSECT, 1), &[]),
        Mode::new(
            &modify(
                target(),
                &[
                    Modification::ModifyPt(1, 1),
                    Modification::AddKeywords(Keywords::TRAMPLE),
                ],
                Duration::EndOfTurn,
            ),
            &[TargetSpec::creature()],
        ),
        Mode::new(
            &regenerate(target()),
            &[TargetSpec::one(
                TargetKind::Permanent,
                Filter::Subtype(Subtype::Beast),
            )],
        ),
    ]))])
    .card()
    .creating(&[&INSECT]);
