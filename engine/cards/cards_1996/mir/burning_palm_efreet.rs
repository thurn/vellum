// Generated from the card store by `just card header`: notes go below the end marker.
//! Burning Palm Efreet {2}{R}{R}
//! Creature — Efreet, 2/2
//!
//! {1}{R}{R}: This creature deals 2 damage to target creature with flying and that creature loses
//! flying until end of turn.
// End of the generated card header.
// Provisional (unread f612574cadcf, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BurningPalmEfreet
    .abilities(&[Ability::activated(Cost::mana(mana("{1}{R}{R}")))
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Keywords(Keywords::FLYING),
            ]),
        ))
        .effect(&sequence(&[
            Effect::DealDamage {
                to: Recipients::Permanents(target()),
                amount: Amount::Fixed(2),
            },
            modify(
                target(),
                &[Modification::LoseKeywords(Keywords::FLYING)],
                Duration::EndOfTurn,
            ),
        ]))])
    .wordings(&[Wording::of(0)
        .joined(&[Join::And])
        .refers(&[(1, Reference::That(ReferenceNoun::Creature))])])
    .card();
