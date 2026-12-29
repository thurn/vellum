// Generated from the card store by `just card header`: notes go below the end marker.
//! Druid of Purification {3}{G}
//! Creature — Human Druid, 2/3
//!
//! When this creature enters, starting with you, each player may choose an artifact or enchantment
//! you don't control. Destroy each permanent chosen this way.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const ARTIFACT_OR_ENCHANTMENT_YOU_DONT_CONTROL: Filter = Filter::All(&[
    Filter::AnyOf(&[
        Filter::Types(Types::ARTIFACT),
        Filter::Types(Types::ENCHANTMENT),
    ]),
    Filter::Not(&Filter::Whose(&Players::You)),
]);

pub static CARD: CardDef = Printed::DruidOfPurification
    .abilities(&[when_enters(&sequence(&[
        Effect::Choice(ChoiceEffect::EachMayChoosePermanent(
            ARTIFACT_OR_ENCHANTMENT_YOU_DONT_CONTROL,
        )),
        destroy(those()),
    ]))])
    .card();
