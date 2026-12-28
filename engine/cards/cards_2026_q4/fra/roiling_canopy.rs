// Generated from the card store by `just card header`: notes go below the end marker.
//! Roiling Canopy
//! Land
//!
//! This land enters tapped.
//! Whenever a Forest you control enters, if you control at least five other Forests, target
//! creature you control gets +3/+3 until end of turn.
//! {T}: Add {G}.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const TRIGGER: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Enters,
    vellum_card::Subject::A(Filter::All(&[
        Filter::Subtype(Subtype::Forest),
        Filter::Whose(&Players::You),
    ])),
);

const AT_LEAST_FIVE_OTHER_FORESTS: Condition = Condition::Compare(
    Amount::Count(&permanents(Filter::All(&[
        Filter::Subtype(Subtype::Forest),
        Filter::Whose(&Players::You),
        Filter::Not(&Filter::OneOf(&Objects::TriggeredOn)),
    ]))),
    Comparison::AtLeast,
    Amount::Fixed(5),
);

pub static CARD: CardDef = Printed::RoilingCanopy
    .abilities(&[
        Ability::replacing(&Replacement::ENTERS_TAPPED),
        Ability::triggered(&TRIGGER)
            .only_if(&AT_LEAST_FIVE_OTHER_FORESTS)
            .target(&TargetSpec::permanent(creature_you_control()))
            .effect(&modify(
                target(),
                &[Modification::ModifyPt(3, 3)],
                Duration::EndOfTurn,
            )),
        Ability::tap_for_mana(ManaSet::one(ManaColor::Green)),
    ])
    .card();
