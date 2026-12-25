// Generated from the card store by `just card header`: notes go below the end marker.
//! The Super Hero Civil War {3}{R}{W}
//! Enchantment — Saga
//!
//! (As this Saga enters and after your draw step, add a lore counter. Sacrifice after III.)
//! I — Gain control of up to two target creatures with total mana value 6 or less for as long as
//! this Saga remains on the battlefield.
//! II — Creatures you control get +1/+1 and gain vigilance until end of turn.
//! III — Target creature you control fights up to one other target creature.
// End of the generated card header.
// Provisional (unread f0401ee9360d, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TheSuperHeroCivilWar
    .abilities(&[
        Ability::chapter(1)
            .target(
                &TargetSpec::up_to(2, TargetKind::Permanent, Filter::Types(Types::CREATURE))
                    .total_at_most(Stat::ManaValue, &Amount::Fixed(6)),
            )
            .effect(&modify(
                target(),
                &[Modification::Control],
                Duration::WhileSource(SourceBound::REMAINS),
            )),
        Ability::chapter(2).effect(&modify(
            permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
            ])),
            &[
                Modification::ModifyPt(1, 1),
                Modification::AddKeywords(Keywords::VIGILANCE),
            ],
            Duration::EndOfTurn,
        )),
        Ability::chapter(3)
            .targeting(&[
                TargetSpec::one(
                    TargetKind::Permanent,
                    Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
                ),
                TargetSpec::up_to_one(TargetKind::Permanent, Filter::Types(Types::CREATURE))
                    .distinct(),
            ])
            .effect(&fight(target(), nth_target(1))),
    ])
    .card();
