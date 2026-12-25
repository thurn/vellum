// Generated from the card store by `just card header`: notes go below the end marker.
//! Urborg Repossession {B}
//! Sorcery
//!
//! Kicker {1}{G} (You may pay an additional {1}{G} as you cast this spell.)
//! Return target creature card from your graveyard to your hand. You gain 2 life. If this spell was
//! kicked, return another target permanent card from your graveyard to your hand.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::UrborgRepossession
    .abilities(&[Ability::spell()
        .targeting(&[
            TargetSpec::one(
                TargetKind::GraveyardCard,
                Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
            ),
            TargetSpec::one(
                TargetKind::GraveyardCard,
                Filter::All(&[
                    Filter::Types(Types::PERMANENT),
                    Filter::Whose(&Players::You),
                ]),
            )
            .distinct()
            .if_paid(CastingKind::Kicker),
        ])
        .effect(&sequence(&[
            return_to_hand(target()),
            gain_life(you(), 2),
            if_then(
                Condition::Paid(CastingKind::Kicker),
                &return_to_hand(nth_target(1)),
            ),
        ]))])
    .casting(&[CastingOption::Kicker {
        cost: mana("{1}{G}"),
        min_x: 0,
        parts: &[],
    }])
    .card();
