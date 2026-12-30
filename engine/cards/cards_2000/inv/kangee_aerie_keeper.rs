// Generated from the card store by `just card header`: notes go below the end marker.
//! Kangee, Aerie Keeper {2}{W}{U}
//! Legendary Creature — Bird Wizard, 2/2
//!
//! Kicker {X}{2} (You may pay an additional {X}{2} as you cast this spell.)
//! Flying
//! When Kangee enters, if it was kicked, put X feather counters on it.
//! Other Bird creatures get +1/+1 for each feather counter on Kangee.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const FEATHERS: Amount = Amount::Counters(Objects::This, CounterKind::Feather);

pub static CARD: CardDef = Printed::KangeeAerieKeeper
    .keywords(Keywords::FLYING)
    .casting(&[CastingOption::Kicker {
        cost: mana("{X}{2}"),
        min_x: 0,
        parts: &[],
    }])
    .abilities(&[
        Ability::triggered(&Trigger::ENTERS)
            .only_if(&Condition::Paid(CastingKind::Kicker))
            .effect(&Effect::AddCounters {
                objects: this(),
                kind: CounterKind::Feather,
                count: Amount::X,
            }),
        Ability::static_ability(&LayerSpec {
            affected: Objects::Other(&permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Subtype(Subtype::Bird),
            ]))),
            condition: None,
            modifications: &[Modification::pt_by(&FEATHERS, &FEATHERS, PtSigns::Plus)],
        }),
    ])
    .card();
