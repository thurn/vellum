// Generated from the card store by `just card header`: notes go below the end marker.
//! Fragmentize {W}
//! Sorcery
//!
//! Destroy target artifact or enchantment with mana value 4 or less.
// End of the generated card header.
// Provisional (unread 1f008387e3dc, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Fragmentize
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::AnyOf(&[
                Filter::All(&[Filter::Types(Types::ARTIFACT), mana_value_at_most(4)]),
                Filter::All(&[Filter::Types(Types::ENCHANTMENT), mana_value_at_most(4)]),
            ]),
        ))
        .effect(&destroy(target()))])
    .card();
