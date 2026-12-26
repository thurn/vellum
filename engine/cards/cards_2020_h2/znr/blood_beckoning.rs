// Generated from the card store by `just card header`: notes go below the end marker.
//! Blood Beckoning {B}
//! Sorcery
//!
//! Kicker {3} (You may pay an additional {3} as you cast this spell.)
//! Return target creature card from your graveyard to your hand. If this spell was kicked, instead
//! return two target creature cards from your graveyard to your hand.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const YOUR_CREATURE: Filter = Filter::All(&[creature(), yours()]);

pub static CARD: CardDef = Printed::BloodBeckoning
    .abilities(&[Ability::spell()
        .targeting(&[
            TargetSpec::graveyard_card(YOUR_CREATURE).unless_paid(CastingKind::Kicker),
            TargetSpec::exactly(2, TargetKind::GraveyardCard, YOUR_CREATURE)
                .if_paid(CastingKind::Kicker),
        ])
        .effect(&if_else(
            Condition::Paid(CastingKind::Kicker),
            &return_to_hand(nth_target(1)),
            &return_to_hand(target()),
        ))])
    .casting(&[CastingOption::Kicker {
        cost: mana("{3}"),
        min_x: 0,
        parts: &[],
    }])
    .card();
