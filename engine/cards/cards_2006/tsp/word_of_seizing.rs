// Generated from the card store by `just card header`: notes go below the end marker.
//! Word of Seizing {3}{R}{R}
//! Instant
//!
//! Split second (As long as this spell is on the stack, players can't cast spells or activate
//! abilities that aren't mana abilities.)
//! Untap target permanent and gain control of it until end of turn. It gains haste until end of
//! turn.
// End of the generated card header.
// Provisional (unread 4a28b833de98, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::WordOfSeizing
    .abilities(&[
        Ability::split_second(),
        Ability::spell()
            .target(&TargetSpec::one(TargetKind::Permanent, Filter::Any))
            .effect(&sequence(&[
                Effect::Untap(target()),
                modify(target(), &[Modification::Control], Duration::EndOfTurn),
                modify(
                    target(),
                    &[Modification::AddKeywords(Keywords::HASTE)],
                    Duration::EndOfTurn,
                ),
            ])),
    ])
    .wordings(&[Wording::of(1)
        .joined(&[Join::And, Join::Stop])
        .refers(&[(0, Reference::It)])])
    .card();
