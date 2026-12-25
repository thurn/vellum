// Generated from the card store by `just card header`: notes go below the end marker.
//! Zuko's Conviction {B}
//! Instant
//!
//! Kicker {4} (You may pay an additional {4} as you cast this spell.)
//! Return target creature card from your graveyard to your hand. If this spell was kicked, instead
//! put that card onto the battlefield tapped.
// End of the generated card header.
// Provisional (proof, sampled): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ZukosConviction
    .abilities(&[Ability::spell()
        .target(&TargetSpec::graveyard_card(Filter::All(&[
            Filter::Types(Types::CREATURE),
            yours(),
        ])))
        .effect(&if_else(
            Condition::Paid(CastingKind::Kicker),
            &put_onto_battlefield(&PutOnto {
                objects: target(),
                under: None,
                tapped: true,
                linked: false,
                attacking: None,
                counters: &[],
                changed: &[],
                attacking_if: None,
                counters_if: None,
            }),
            &return_to_hand(target()),
        ))])
    .casting(&[CastingOption::Kicker {
        cost: mana("{4}"),
        min_x: 0,
        parts: &[],
    }])
    .card();
