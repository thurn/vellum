// Generated from the card store by `just card header`: notes go below the end marker.
//! You Come to the Gnoll Camp {1}{R}
//! Instant
//!
//! Choose one —
//! • Intimidate Them — Up to two target creatures can't block this turn.
//! • Fend Them Off — Target creature gets +3/+1 until end of turn.
// End of the generated card header.
// Provisional (unread b3d8e34a1bf2, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::YouComeToTheGnollCamp
    .abilities(&[Ability::modal(&Modal::choose_one(&[
        Mode::new(
            &change_rule(
                &RuleChange {
                    players: Players::You,
                    what: Governed::Block(target()),
                    when: When::Never,
                },
                Duration::EndOfTurn,
            ),
            &[TargetSpec::up_to(
                2,
                TargetKind::Permanent,
                Filter::Types(Types::CREATURE),
            )],
        )
        .costed(ManaCost::NONE, Some("Intimidate Them")),
        Mode::new(
            &modify(
                target(),
                &[Modification::ModifyPt(3, 1)],
                Duration::EndOfTurn,
            ),
            &[TargetSpec::creature()],
        )
        .costed(ManaCost::NONE, Some("Fend Them Off")),
    ]))])
    .wordings(&[Wording::of(0).refers(&[(0, Reference::It)])])
    .card();
