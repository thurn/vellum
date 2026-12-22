// Generated from the card store by `just card header`: notes go below the end marker.
//! Vitality Charm {G}
//! Instant
//!
//! Choose one —
//! • Create a 1/1 green Insect creature token.
//! • Target creature gets +1/+1 and gains trample until end of turn.
//! • Regenerate target Beast.
// End of the generated card header.
// Phase draft d52a8c9571c7: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;
// Token printings as made by: Vitality Charm
static INSECT: CardDef = Token::InsectToken.card();

pub static CARD: CardDef = Printed::VitalityCharm
    .abilities(&[Ability::modal(&Modal {
        tiered: false,
        choose: ModeCount::ONE,
        repeat: false,
        extra: None,
        modes: &[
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
        ],
        spree: false,
    })])
    .card()
    .creating(&[&INSECT]);
