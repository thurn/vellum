// Generated from the card store by `just card header`: notes go below the end marker.
//! Shredder, Unrelenting {4}{B}
//! Legendary Creature — Human Ninja, 6/4
//!
//! Sneak {3}{B} (You may cast this spell for {3}{B} if you also return an unblocked attacker you
//! control to hand during the declare blockers step. He enters tapped and attacking.)
//! Deathtouch
//! Whenever Shredder enters or attacks, another target creature you control gains deathtouch until
//! end of turn.
// End of the generated card header.
// Provisional (unread 4f1f79e080df, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
static PAIRED_EFFECT_0: Effect = modify(
    target(),
    &[Modification::AddKeywords(Keywords::DEATHTOUCH)],
    Duration::EndOfTurn,
);

pub static CARD: CardDef = Printed::ShredderUnrelenting
    .keywords(Keywords::DEATHTOUCH)
    .abilities(&[
        Ability::triggered(&Trigger::ENTERS)
            .target(
                &TargetSpec::one(
                    TargetKind::Permanent,
                    Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
                )
                .other(),
            )
            .effect(&PAIRED_EFFECT_0),
        Ability::triggered(&Trigger::ATTACKS)
            .target(
                &TargetSpec::one(
                    TargetKind::Permanent,
                    Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
                )
                .other(),
            )
            .effect(&PAIRED_EFFECT_0)
            .in_paragraph_before(),
    ])
    .casting(&[CastingOption::keyed(CostKeyword::Sneak, mana("{3}{B}"))])
    .card();
