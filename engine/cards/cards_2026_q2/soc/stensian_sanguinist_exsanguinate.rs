// Generated from the card store by `just card header`: notes go below the end marker.
//! Stensian Sanguinist {1}{B}
//! Creature — Vampire Cleric, 2/2
//!
//! Whenever you attack, target creature gains deathtouch until end of turn. Whenever that creature
//! deals combat damage to a player this combat, this creature becomes prepared. (While it's
//! prepared, you may cast a copy of its spell. Doing so unprepares it.)
//!
//! Exsanguinate {X}{B}{B}
//! Sorcery
//!
//! Each opponent loses X life. You gain life equal to the life lost this way.
// End of the generated card header.
// Provisional (proof, no-oracle, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = card_with_shape(
    Card::StensianSanguinistExsanguinate,
    PrintedShape::StensianSanguinist,
    &[
        Printed::StensianSanguinist.abilities(&[
            Ability::triggered(&Trigger::attack(Players::You))
                .target(&TargetSpec::one(TargetKind::Permanent, creature()))
                .effect(&sequence(&[
                    modify(
                        target(),
                        &[Modification::AddKeywords(Keywords::DEATHTOUCH)],
                        Duration::EndOfTurn,
                    ),
                    delay_with(1, target()),
                ])),
            Ability::triggered(
                &Trigger::deals_damage(
                    vellum_card::Subject::Carried(Filter::Any),
                    vellum_card::Dealing::Combat,
                    vellum_card::DealtTo::Player,
                )
                .until(Duration::EndOfCombat),
            )
            .effect(&Effect::SetPrepared {
                objects: this(),
                prepared: true,
            }),
        ]),
        Printed::Exsanguinate.abilities(&[Ability::spell().effect(&sequence(&[
            Effect::LoseLife {
                player: Players::EachOpponent,
                amount: Amount::X,
            },
            Effect::GainLife {
                player: you(),
                amount: Amount::ThatMany,
            },
        ]))]),
    ],
);
