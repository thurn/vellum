// Generated from the card store by `just card header`: notes go below the end marker.
//! Mausoleum Wanderer {U}
//! Creature — Spirit, 1/1
//!
//! Flying
//! Whenever another Spirit you control enters, this creature gets +1/+1 until end of turn.
//! Sacrifice this creature: Counter target instant or sorcery spell unless its controller pays {X},
//! where X is this creature's power.
// End of the generated card header.
// Provisional (unread 9d72847d13e3, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Enters,
    vellum_card::Subject::Another(Filter::All(&[
        Filter::Subtype(Subtype::Spirit),
        Filter::Whose(&Players::You),
    ])),
);

pub static CARD: CardDef = Printed::MausoleumWanderer
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::triggered(&TRIGGER_0).effect(&modify(
            this(),
            &[Modification::ModifyPt(1, 1)],
            Duration::EndOfTurn,
        )),
        Ability::activated(Cost::of_parts(&[CostPart::SACRIFICE]))
            .where_x()
            .target(&TargetSpec::one(
                TargetKind::Spell,
                Filter::AnyOf(&[Filter::Types(Types::INSTANT), Filter::Types(Types::SORCERY)]),
            ))
            .effect(&unless(
                &counter(target()),
                its_controller(),
                Cost::part(&CostPart::GenericFor(&Amount::Power(Objects::This))),
            )),
    ])
    .wordings(&[Wording::of(1).refers(&[(1, Reference::It), (2, Reference::Name)])])
    .card();
