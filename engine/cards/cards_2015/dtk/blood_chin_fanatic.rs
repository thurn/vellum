// Generated from the card store by `just card header`: notes go below the end marker.
//! Blood-Chin Fanatic {1}{B}{B}
//! Creature — Orc Warrior, 3/3
//!
//! {1}{B}, Sacrifice another Warrior creature: Target player loses X life and you gain X life,
//! where X is the sacrificed creature's power.
// End of the generated card header.
// Provisional (unread 1513b680adf5, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BloodChinFanatic
    .abilities(&[Ability::activated(Cost::of(
        mana("{1}{B}"),
        &[CostPart::sacrifice_another(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Subtype(Subtype::Warrior),
        ]))],
    ))
    .where_x()
    .target(&TargetSpec::player())
    .effect(&sequence(&[
        Effect::LoseLife {
            player: target_player(),
            amount: Amount::Power(Objects::Paid(CostAction::Sacrifice)),
        },
        Effect::GainLife {
            player: you(),
            amount: Amount::Power(Objects::Paid(CostAction::Sacrifice)),
        },
    ]))])
    .wordings(&[Wording::of(0).joined(&[Join::And])])
    .card();
