// Generated from the card store by `just card header`: notes go below the end marker.
//! Storm, Queen of Wakanda {3}{G}{W}
//! Legendary Creature — Mutant Noble Hero, 4/5
//!
//! Flying
//! Whenever Storm attacks, until end of turn, another target attacking creature gains flying and
//! gets +X/+0, where X is Storm's power.
//! Whenever a creature with flying attacks you, Storm deals damage equal to her power to that
//! creature.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
pub static CARD: CardDef = Printed::StormQueenOfWakanda
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::triggered(&Trigger::ATTACKS)
            .where_x()
            .target(
                &TargetSpec::one(
                    TargetKind::Permanent,
                    Filter::All(&[Filter::Types(Types::CREATURE), Filter::Attacking]),
                )
                .other(),
            )
            .effect(&modify(
                target(),
                &[
                    Modification::AddKeywords(Keywords::FLYING),
                    Modification::pt_by(
                        &Amount::Power(Objects::This),
                        &Amount::Fixed(0),
                        PtSigns::Plus,
                    ),
                ],
                Duration::EndOfTurn,
            )),
        Ability::triggered(&Trigger::of(
            TriggerEvent::Attacks,
            vellum_card::Subject::A(Filter::All(&[
                creature(),
                Filter::Keywords(Keywords::FLYING),
                Filter::AttackingPlayer(&Players::You),
            ])),
        ))
        .effect(&Effect::DealDamage {
            to: Recipients::Permanents(that_card()),
            amount: Amount::Power(Objects::This),
        }),
    ])
    .wordings(&[Wording::of(0)
        .joined(&[Join::And])
        .refers(&[(1, Reference::Name)])])
    .card();
