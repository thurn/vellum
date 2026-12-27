// Generated from the card store by `just card header`: notes go below the end marker.
//! Floodchaser {5}{U}
//! Creature — Elemental, 0/0
//!
//! This creature enters with six +1/+1 counters on it.
//! This creature can't attack unless defending player controls an Island.
//! {U}, Remove a +1/+1 counter from this creature: Target land becomes an Island until end of turn.
// End of the generated card header.
// Provisional (unread 2fdc723a487a, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Floodchaser
    .abilities(&[
        Ability::replacing(&Replacement::enters_with_counters(
            CounterKind::PlusOne,
            &Amount::Fixed(6),
        )),
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::Attack(Objects::This),
            when: When::Never,
        })
        .only_if(&Condition::Not(&Condition::Compare(
            Amount::Count(&permanents_controlled_by(
                &Players::DefendingPlayer,
                Filter::Subtype(Subtype::Island),
            )),
            Comparison::AtLeast,
            Amount::Fixed(1),
        ))),
        Ability::activated(Cost::of(
            mana("{U}"),
            &[CostPart::remove(CounterKind::PlusOne)],
        ))
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::Types(Types::LAND),
        ))
        .effect(&modify(
            target(),
            &[Modification::SetLandTypes(BasicLandTypes::ISLAND)],
            Duration::EndOfTurn,
        )),
    ])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::It)])])
    .card();
