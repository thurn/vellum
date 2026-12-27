// Generated from the card store by `just card header`: notes go below the end marker.
//! General Leo Cristophe {4}{W}
//! Legendary Creature — Human Soldier, 2/2
//!
//! When General Leo Cristophe enters, return up to one target creature card with mana value 3 or
//! less from your graveyard to the battlefield. Then put a +1/+1 counter on General Leo Cristophe
//! for each creature you control.
// End of the generated card header.

use crate::prelude::*;

pub static CARD: CardDef = Printed::GeneralLeoCristophe
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .target(&TargetSpec::up_to_one(
            TargetKind::GraveyardCard,
            Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
                mana_value_at_most(3),
            ]),
        ))
        .effect(&sequence(&[
            return_to_battlefield(target()),
            Effect::AddCounters {
                objects: this(),
                kind: CounterKind::PlusOne,
                count: Amount::Count(&permanents(Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Whose(&Players::You),
                ]))),
            },
        ]))])
    .wordings(&[Wording::of(0)
        .joined(&[Join::StopThen])
        .refers(&[(1, Reference::Name)])])
    .card();
