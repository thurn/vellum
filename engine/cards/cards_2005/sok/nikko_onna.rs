// Generated from the card store by `just card header`: notes go below the end marker.
//! Nikko-Onna {2}{W}
//! Creature — Spirit, 2/2
//!
//! When this creature enters, destroy target enchantment.
//! Whenever you cast a Spirit or Arcane spell, you may return this creature to its owner's hand.
// End of the generated card header.
// Provisional (unread 27ee2893c1e0, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::NikkoOnna
    .abilities(&[
        Ability::triggered(&Trigger::ENTERS)
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::Types(Types::ENCHANTMENT),
            ))
            .effect(&destroy(target())),
        Ability::triggered(&Trigger::casts(
            Players::You,
            Filter::AnyOf(&[
                Filter::Subtype(Subtype::Spirit),
                Filter::Subtype(Subtype::Arcane),
            ]),
        ))
        .effect(&may(you(), &return_to_hand(this()))),
    ])
    .card();
