// Generated from the card store by `just card header`: notes go below the end marker.
//! Rimewind Taskmage {1}{U}
//! Creature — Human Wizard, 1/2
//!
//! {1}, {T}: You may tap or untap target permanent. Activate only if you control four or more snow
//! permanents.
// End of the generated card header.
// Provisional (unread 5025098a6bfb, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RimewindTaskmage
    .abilities(
        &[Ability::activated(Cost::of(mana("{1}"), &[CostPart::TAP]))
            .only_if(&Condition::Compare(
                Amount::Count(&permanents(Filter::All(&[
                    Filter::Types(Types::PERMANENT),
                    Filter::Whose(&Players::You),
                    Filter::InZone(Zone::Battlefield),
                    Filter::Supertypes(Supertypes::SNOW),
                ]))),
                Comparison::AtLeast,
                Amount::Fixed(4),
            ))
            .target(&TargetSpec::one(TargetKind::Permanent, Filter::Any))
            .effect(&may(
                you(),
                &if_else(
                    Condition::Is(target(), Filter::Tapped),
                    &Effect::Untap(target()),
                    &Effect::Tap(target()),
                ),
            ))],
    )
    .card();
