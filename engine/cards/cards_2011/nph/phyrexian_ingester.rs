// Generated from the card store by `just card header`: notes go below the end marker.
//! Phyrexian Ingester {6}{U}
//! Creature — Phyrexian Beast, 3/3
//!
//! Imprint — When this creature enters, you may exile target nontoken creature.
//! This creature gets +X/+Y, where X is the exiled creature card's power and Y is its toughness.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "The exiled creature card": a card that is no creature card in exile, such as a land that was
/// a creature on the battlefield, gives no bonus, as a ruling says.
const EXILED: Objects = matching(&exiled_with_this(), creature());

pub static CARD: CardDef = Printed::PhyrexianIngester
    .abilities(&[
        Ability::triggered(&Trigger::ENTERS)
            .imprint()
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[Filter::Types(Types::CREATURE), Filter::Not(&Filter::Token)]),
            ))
            .effect(&may(you(), &exile_linked(target()))),
        Ability::static_ability(&LayerSpec {
            affected: Objects::This,
            condition: None,
            modifications: &[Modification::plus_pt_by(
                &Amount::Power(EXILED),
                &Amount::Toughness(EXILED),
            )],
        }),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
