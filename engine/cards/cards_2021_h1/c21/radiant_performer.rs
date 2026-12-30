// Generated from the card store by `just card header`: notes go below the end marker.
//! Radiant Performer {3}{R}{R}
//! Creature — Human Wizard, 2/2
//!
//! Flash
//! When this creature enters, if you cast it from your hand, choose target spell or ability that
//! targets only a single permanent or player. Copy that spell or ability for each other permanent
//! or player the spell or ability could target. Each copy targets a different one of those
//! permanents and players.
// End of the generated card header.

use crate::prelude::*;

/// "A single permanent or player" (see CR 115.9c).
const PERMANENT_OR_PLAYER: Recipients = Recipients::Both(each_player(), permanents(Filter::Any));

pub static CARD: CardDef = Printed::RadiantPerformer
    .keywords(Keywords::FLASH)
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .only_if(&Condition::CastFrom(Objects::This, Zone::Hand))
        .target(&TargetSpec::one(
            TargetKind::SpellOrAbility,
            Filter::Targets {
                what: &PERMANENT_OR_PLAYER,
                only: true,
            },
        ))
        .effect(&Effect::OnStack(StackEffect::CopyForEachPermanentOrPlayer(
            target(),
        )))])
    .card();
