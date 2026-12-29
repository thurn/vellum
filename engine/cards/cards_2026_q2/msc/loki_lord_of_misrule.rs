// Generated from the card store by `just card header`: notes go below the end marker.
//! Loki, Lord of Misrule {3}{U}
//! Legendary Creature — God Sorcerer Villain, 3/4
//!
//! {U}, {T}: Choose target creature you control. Each creature you control other than the chosen
//! creature becomes a copy of that creature until end of turn, except it isn't legendary. Activate
//! only as a sorcery.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::LokiLordOfMisrule
    .abilities(
        &[Ability::activated(Cost::of(mana("{U}"), &[CostPart::TAP]))
            .as_a_sorcery()
            .target(&TargetSpec::permanent(creature_you_control()))
            .effect(&Effect::BecomeCopy {
                objects: permanents(Filter::All(&[
                    creature_you_control(),
                    Filter::Not(&Filter::OneOf(&target())),
                ])),
                of: target(),
                except: Some(ExceptIx::new(0)),
                duration: Duration::EndOfTurn,
            })],
    )
    .excepts(&[CopyException(&[CopyChange::WithoutSupertypes(
        Supertypes::LEGENDARY,
    )])])
    .card();
