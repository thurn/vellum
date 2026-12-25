// Generated from the card store by `just card header`: notes go below the end marker.
//! Witch Enchanter {3}{W}
//! Creature — Human Warlock, 2/2
//!
//! When this creature enters, destroy target artifact or enchantment an opponent controls.
//!
//! Witch-Blessed Meadow
//! Land
//!
//! As this land enters, you may pay 3 life. If you don't, it enters tapped.
//! {T}: Add {W}.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = card_with_shape(
    Card::WitchEnchanter,
    PrintedShape::WitchEnchanter,
    &[
        Printed::WitchEnchanter.abilities(&[Ability::triggered(&Trigger::ENTERS)
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[
                    Filter::AnyOf(&[
                        Filter::Types(Types::ARTIFACT),
                        Filter::Types(Types::ENCHANTMENT),
                    ]),
                    Filter::Whose(&Players::EachOpponent),
                ]),
            ))
            .effect(&destroy(target()))]),
        Printed::WitchBlessedMeadow.abilities(&[
            Ability::replacing(&Replacement::enters_tapped_unless_pay_life(3)),
            Ability::tap_for_mana(ManaSet::one(ManaColor::White)),
        ]),
    ],
);
