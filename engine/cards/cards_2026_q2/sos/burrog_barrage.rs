// Generated from the card store by `just card header`: notes go below the end marker.
//! Burrog Barrage {1}{G}
//! Instant
//!
//! Target creature you control gets +1/+0 until end of turn if you've cast another instant or
//! sorcery spell this turn. Then it deals damage equal to its power to up to one target creature an
//! opponent controls.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "If you've cast another instant or sorcery spell this turn", as this spell resolves: a spell
/// that was cast is one of those counted and is left out, and a copy was never counted.
const CAST_ANOTHER: Condition = Condition::Compare(
    Amount::If {
        condition: &Condition::Cast(Objects::This),
        then: &Amount::Difference(&CAST, &Amount::Fixed(1)),
        otherwise: &CAST,
    },
    Comparison::AtLeast,
    Amount::Fixed(1),
);

const CAST: Amount = Amount::Tally(
    Players::You,
    Tally::InstantsAndSorceriesCast,
    Span::ThisTurn,
);

pub static CARD: CardDef = Printed::BurrogBarrage
    .abilities(&[Ability::spell()
        .targeting(&[
            TargetSpec::permanent(Filter::All(&[creature(), yours()])),
            TargetSpec::up_to_one(
                TargetKind::Permanent,
                Filter::All(&[creature(), Filter::Whose(&Players::EachOpponent)]),
            ),
        ])
        .effect(&sequence(&[
            if_then(
                CAST_ANOTHER,
                &modify(
                    target(),
                    &[Modification::ModifyPt(1, 0)],
                    Duration::EndOfTurn,
                ),
            ),
            damage_from(
                target(),
                &Recipients::Permanents(nth_target(1)),
                Amount::Power(target()),
            ),
        ]))])
    .card();
