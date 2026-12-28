// Generated from the card store by `just card header`: notes go below the end marker.
//! Rimewind Cryomancer {3}{U}
//! Creature — Human Wizard, 2/3
//!
//! {1}, {T}: Counter target activated ability. Activate only if you control four or more snow
//! permanents. (Mana abilities can't be targeted.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RimewindCryomancer
    .abilities(
        &[Ability::activated(Cost::of(mana("{1}"), &[CostPart::TAP]))
            .only_if(&Condition::Compare(
                Amount::Count(&permanents(Filter::All(&[
                    Filter::Supertypes(Supertypes::SNOW),
                    yours(),
                ]))),
                Comparison::AtLeast,
                Amount::Fixed(4),
            ))
            .target(&TargetSpec::one(TargetKind::ActivatedAbility, Filter::Any))
            .effect(&counter(target()))],
    )
    .card();
