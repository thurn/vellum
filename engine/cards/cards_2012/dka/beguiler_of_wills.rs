// Generated from the card store by `just card header`: notes go below the end marker.
//! Beguiler of Wills {3}{U}{U}
//! Creature — Human Wizard, 1/1
//!
//! {T}: Gain control of target creature with power less than or equal to the number of creatures
//! you control.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const YOUR_CREATURES: Objects = permanents(Filter::All(&[creature(), yours()]));

pub static CARD: CardDef = Printed::BeguilerOfWills
    .abilities(&[Ability::activated(Cost::of_parts(&[CostPart::TAP]))
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[
                creature(),
                Filter::stat(
                    Stat::Power,
                    Comparison::AtMost,
                    StatValue::Amount(&Amount::Count(&YOUR_CREATURES)),
                ),
            ]),
        ))
        .effect(&modify(
            target(),
            &[Modification::Control],
            Duration::Indefinite,
        ))])
    .card();
