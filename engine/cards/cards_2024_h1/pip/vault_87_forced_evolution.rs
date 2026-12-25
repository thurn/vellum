// Generated from the card store by `just card header`: notes go below the end marker.
//! Vault 87: Forced Evolution {3}{G}{U}
//! Enchantment — Saga
//!
//! (As this Saga enters and after your draw step, add a lore counter. Sacrifice after III.)
//! I — Gain control of target non-Mutant creature for as long as you control this Saga.
//! II — Put a +1/+1 counter on target creature you control. It becomes a Mutant in addition to its
//! other types.
//! III — Draw cards equal to the greatest power among Mutants you control.
// End of the generated card header.
// Provisional (unread cd9e372b77c7, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Vault87ForcedEvolution
    .abilities(&[
        Ability::chapter(1)
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Not(&Filter::Subtype(Subtype::Mutant)),
                ]),
            ))
            .effect(&modify(
                target(),
                &[Modification::Control],
                Duration::WhileSource(SourceBound::YOU_CONTROL),
            )),
        Ability::chapter(2)
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
            ))
            .effect(&sequence(&[
                add_counters(target(), CounterKind::PlusOne, 1),
                modify(
                    target(),
                    &[Modification::AddSubtype(Subtype::Mutant)],
                    Duration::Indefinite,
                ),
            ])),
        Ability::chapter(3).effect(&Effect::Draw {
            player: you(),
            count: Amount::Greatest(
                Stat::Power,
                &permanents(Filter::All(&[
                    Filter::Subtype(Subtype::Mutant),
                    Filter::Whose(&Players::You),
                ])),
            ),
        }),
    ])
    .card();
