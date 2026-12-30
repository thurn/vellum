// Generated from the card store by `just card header`: notes go below the end marker.
//! Mirko, Obsessive Theorist {1}{U}{B}
//! Legendary Creature — Vampire Detective, 1/3
//!
//! Flying, vigilance
//! Whenever you surveil, put a +1/+1 counter on Mirko.
//! At the beginning of your end step, you may return target creature card with power less than
//! Mirko's from your graveyard to the battlefield with a finality counter on it. (If it would die,
//! exile it instead.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::PutOnto;

pub static CARD: CardDef = Printed::MirkoObsessiveTheorist
    .keywords(Keywords::FLYING.union(Keywords::VIGILANCE))
    .abilities(&[
        Ability::triggered(&Trigger::surveils(Players::You)).effect(&add_counters(
            this(),
            CounterKind::PlusOne,
            1,
        )),
        Ability::triggered(&Trigger::step(TurnStep::End, Players::You))
            .target(&TargetSpec::one(
                TargetKind::GraveyardCard,
                Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Owned(&Players::You),
                    Filter::stat(Stat::Power, Comparison::LessThan, StatValue::SourcePower),
                ]),
            ))
            .effect(&may(
                you(),
                &put_onto_battlefield(&PutOnto {
                    objects: target(),
                    under: None,
                    tapped: false,
                    linked: false,
                    attacking: None,
                    counters: &[(CounterKind::Finality, Amount::Fixed(1))],
                    changed: &[],
                    attacking_if: None,
                    counters_if: None,
                }),
            )),
    ])
    .wordings(&[Wording::of(1).refers(&[(1, Reference::It)])])
    .card();
