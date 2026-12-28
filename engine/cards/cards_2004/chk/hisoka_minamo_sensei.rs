// Generated from the card store by `just card header`: notes go below the end marker.
//! Hisoka, Minamo Sensei {2}{U}{U}
//! Legendary Creature — Human Wizard, 1/3
//!
//! {2}{U}, Discard a card: Counter target spell if it has the same mana value as the discarded
//! card.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::HisokaMinamoSensei
    .abilities(&[
        Ability::activated(Cost::of(mana("{2}{U}"), &[CostPart::discard(Filter::Any)]))
            .target(&TargetSpec::one(TargetKind::Spell, Filter::Any))
            .effect(&if_then(
                Condition::Compare(
                    Amount::ManaValue(target()),
                    Comparison::Equal,
                    Amount::ManaValue(Objects::Paid(CostAction::Discard)),
                ),
                &counter(target()),
            )),
    ])
    .card();
