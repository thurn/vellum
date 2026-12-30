// Generated from the card store by `just card header`: notes go below the end marker.
//! Marshal's Anthem {2}{W}{W}
//! Enchantment
//!
//! Multikicker {1}{W} (You may pay an additional {1}{W} any number of times as you cast this
//! spell.)
//! Creatures you control get +1/+1.
//! When this enchantment enters, return up to X target creature cards from your graveyard to the
//! battlefield, where X is the number of times this enchantment was kicked.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MarshalsAnthem
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: permanents(creature_you_control()),
            condition: None,
            modifications: &[Modification::ModifyPt(1, 1)],
        }),
        Ability::triggered(&Trigger::ENTERS)
            .target(&TargetSpec::up_to_amount(
                &Amount::Paid(PaidAmount::TimesKicked),
                TargetKind::GraveyardCard,
                Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
            ))
            .effect(&put_onto_battlefield(&onto_battlefield(target()))),
    ])
    .casting(&[CastingOption::Multikicker(mana("{1}{W}"))])
    .card();
