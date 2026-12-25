// Generated from the card store by `just card header`: notes go below the end marker.
//! Xenagos, God of Revels {3}{R}{G}
//! Legendary Enchantment Creature — God, 6/5
//!
//! Indestructible
//! As long as your devotion to red and green is less than seven, Xenagos isn't a creature.
//! At the beginning of combat on your turn, another target creature you control gains haste and
//! gets +X/+X until end of turn, where X is that creature's power.
// End of the generated card header.
// Provisional (unread fd4e2f3b2ddb, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::SpecIx;

pub static CARD: CardDef = Printed::XenagosGodOfRevels
    .keywords(Keywords::INDESTRUCTIBLE)
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::This,
            condition: Some(Condition::Compare(
                Amount::Devotion {
                    players: Players::You,
                    colors: Colors::RED.union(Colors::GREEN),
                },
                Comparison::LessThan,
                Amount::Fixed(7),
            )),
            modifications: &[Modification::RemoveTypes(Types::CREATURE)],
        }),
        Ability::triggered(&Trigger::step(TurnStep::BeginningOfCombat, Players::You))
            .where_x()
            .target(
                &TargetSpec::one(
                    TargetKind::Permanent,
                    Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
                )
                .other(),
            )
            .effect(&modify(
                target(),
                &[
                    Modification::AddKeywords(Keywords::HASTE),
                    Modification::pt_by(
                        &Amount::Power(Objects::Target(SpecIx::new(0))),
                        &Amount::Power(Objects::Target(SpecIx::new(0))),
                        PtSigns::Plus,
                    ),
                ],
                Duration::EndOfTurn,
            )),
    ])
    .wordings(&[Wording::of(1)
        .joined(&[Join::And])
        .refers(&[(0, Reference::That(ReferenceNoun::Creature))])])
    .card();
