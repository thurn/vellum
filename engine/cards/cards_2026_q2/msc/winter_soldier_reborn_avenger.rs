// Generated from the card store by `just card header`: notes go below the end marker.
//! Winter Soldier, Reborn Avenger {4}{W}
//! Legendary Creature — Human Soldier Hero, 3/5
//!
//! Whenever Winter Soldier attacks, return target creature card with mana value less than or equal
//! to Winter Soldier's power from your graveyard to the battlefield. If a Hero enters this way, it
//! enters with an additional +1/+1 counter on it.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static ENTERS_WITH_COUNTERS: PutOnto = PutOnto {
    counters: &[(CounterKind::PlusOne, Amount::Fixed(1))],
    ..onto_battlefield(target())
};

pub static CARD: CardDef = Printed::WinterSoldierRebornAvenger
    .abilities(&[Ability::triggered(&Trigger::ATTACKS)
        .target(&TargetSpec::one(
            TargetKind::GraveyardCard,
            Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
                Filter::stat(Stat::ManaValue, Comparison::AtMost, StatValue::SourcePower),
            ]),
        ))
        .effect(&Effect::Bring(Bring::ReturnCountedByFilter {
            put: &ENTERS_WITH_COUNTERS,
            only: &[(CounterKind::PlusOne, &Filter::Subtype(Subtype::Hero))],
        }))])
    .card();
