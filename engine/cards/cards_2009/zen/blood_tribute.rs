// Generated from the card store by `just card header`: notes go below the end marker.
//! Blood Tribute {4}{B}{B}
//! Sorcery
//!
//! Kicker—Tap an untapped Vampire you control. (You may tap a Vampire you control in addition to
//! any other costs as you cast this spell.)
//! Target opponent loses half their life, rounded up. If this spell was kicked, you gain life equal
//! to the life lost this way.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BloodTribute
    .abilities(&[Ability::spell()
        .target(&TargetSpec::opponent())
        .effect(&sequence(&[
            Effect::LoseLife {
                player: target_player(),
                amount: Amount::Half {
                    of: &Amount::Life(target_player()),
                    round_up: true,
                },
            },
            if_then(
                Condition::Paid(CastingKind::Kicker),
                &Effect::GainLife {
                    player: you(),
                    amount: Amount::ThatMany,
                },
            ),
        ]))])
    .casting(&[CastingOption::Kicker {
        cost: ManaCost::NONE,
        min_x: 0,
        parts: &[CostPart::tap_n(Filter::Subtype(Subtype::Vampire), 1)],
    }])
    .card();
