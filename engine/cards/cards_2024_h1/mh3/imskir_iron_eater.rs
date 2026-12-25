// Generated from the card store by `just card header`: notes go below the end marker.
//! Imskir Iron-Eater {6}{B}{R}
//! Legendary Creature — Demon, 5/5
//!
//! Affinity for artifacts (This spell costs {1} less to cast for each artifact you control.)
//! When Imskir enters, you draw X cards and you lose X life, where X is half the number of
//! artifacts you control, rounded down.
//! {3}{R}, Sacrifice an artifact: Imskir deals damage equal to the sacrificed artifact's mana value
//! to any target.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::SpecIx;

pub static CARD: CardDef = Printed::ImskirIronEater
    .abilities(&[
        Ability::affinity(&AFFINITY_FOR_ARTIFACTS),
        Ability::triggered(&Trigger::ENTERS)
            .where_x()
            .says_you()
            .joined(&[vellum_card::Join::And])
            .effect(&sequence(&[
                Effect::Draw {
                    player: you(),
                    count: Amount::Half {
                        of: &Amount::Count(&permanents(Filter::All(&[
                            Filter::Types(Types::ARTIFACT),
                            Filter::Whose(&Players::You),
                        ]))),
                        round_up: false,
                    },
                },
                Effect::LoseLife {
                    player: you(),
                    amount: Amount::Half {
                        of: &Amount::Count(&permanents(Filter::All(&[
                            Filter::Types(Types::ARTIFACT),
                            Filter::Whose(&Players::You),
                        ]))),
                        round_up: false,
                    },
                },
            ])),
        Ability::activated(Cost::of(
            mana("{3}{R}"),
            &[CostPart::sacrifice(Filter::Types(Types::ARTIFACT))],
        ))
        .target(&TargetSpec::any_target())
        .effect(&Effect::DealDamage {
            to: Recipients::target(SpecIx::new(0)),
            amount: Amount::ManaValue(Objects::Paid(CostAction::Sacrifice)),
        }),
    ])
    .card();
