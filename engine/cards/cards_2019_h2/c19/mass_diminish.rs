// Generated from the card store by `just card header`: notes go below the end marker.
//! Mass Diminish {1}{U}
//! Sorcery
//!
//! Until your next turn, creatures target player controls have base power and toughness 1/1.
//! Flashback {3}{U} (You may cast this card from your graveyard for its flashback cost. Then exile
//! it.)
// End of the generated card header.
// Provisional (unread 37a86dc65614, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MassDiminish
    .abilities(&[Ability::spell()
        .target(&TargetSpec::player())
        .effect(&modify(
            permanents_controlled_by(&target_player(), Filter::Types(Types::CREATURE)),
            &[Modification::SetBasePt(
                &Amount::Fixed(1),
                &Amount::Fixed(1),
            )],
            Duration::UntilYourNextTurn,
        ))])
    .casting(&[CastingOption::Flashback {
        cost: mana("{3}{U}"),
        parts: &[],
    }])
    .card();
