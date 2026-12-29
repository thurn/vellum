// Generated from the card store by `just card header`: notes go below the end marker.
//! Nita, Forum Conciliator {1}{W}{B}
//! Legendary Creature — Human Advisor, 2/3
//!
//! Whenever you cast a spell you don't own, put a +1/+1 counter on each creature you control.
//! {2}, Sacrifice another creature: Exile target instant or sorcery card from an opponent's
//! graveyard. You may cast it this turn, and mana of any type can be spent to cast that spell. If
//! that spell would be put into a graveyard, exile it instead. Activate only as a sorcery.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::NitaForumConciliator
    .abilities(&[
        Ability::triggered(&Trigger::casts(
            Players::You,
            Filter::Not(&Filter::Owned(&Players::You)),
        ))
        .effect(&add_counters(
            permanents(Filter::All(&[creature(), yours()])),
            CounterKind::PlusOne,
            1,
        )),
        Ability::activated(Cost::of(
            mana("{2}"),
            &[CostPart::sacrifice_another(creature())],
        ))
        .as_a_sorcery()
        .target(&TargetSpec::graveyard_card(Filter::All(&[
            Filter::Types(Types::INSTANT.union(Types::SORCERY)),
            Filter::Owned(&Players::EachOpponent),
        ])))
        .effect(&sequence(&[
            exile(target()),
            permit_cast(
                you(),
                those(),
                Duration::EndOfTurn,
                CastTerms::PLAIN
                    .any_mana()
                    .exiled_instead()
                    .worded_this_turn(),
            ),
        ])),
    ])
    .card();
