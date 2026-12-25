// Generated from the card store by `just card header`: notes go below the end marker.
//! Captain America, Steve Rogers {3}{W}{W}
//! Legendary Creature — Human Soldier Hero, 4/4
//!
//! Lifelink (Damage dealt by this creature also causes you to gain that much life.)
//! Whenever Captain America attacks, put a +1/+1 counter on another target creature you control.
//! That creature gains indestructible until end of turn. (Damage and effects that say "destroy"
//! don't destroy it.)
// End of the generated card header.
// Provisional (unread 4a5e91e2d1ac, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CaptainAmericaSteveRogers
    .keywords(Keywords::LIFELINK)
    .abilities(&[Ability::triggered(&Trigger::ATTACKS)
        .target(
            &TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
            )
            .other(),
        )
        .effect(&sequence(&[
            add_counters(target(), CounterKind::PlusOne, 1),
            modify(
                target(),
                &[Modification::AddKeywords(Keywords::INDESTRUCTIBLE)],
                Duration::EndOfTurn,
            ),
        ]))])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::That(ReferenceNoun::Creature))])])
    .card();
