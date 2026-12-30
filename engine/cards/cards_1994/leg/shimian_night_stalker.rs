// Generated from the card store by `just card header`: notes go below the end marker.
//! Shimian Night Stalker {3}{B}{B}
//! Creature — Nightstalker, 4/4
//!
//! {B}, {T}: All damage that would be dealt to you this turn by target attacking creature is dealt
//! to this creature instead.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static BY_TARGET_TO_YOU: DamageMatch = DamageMatch {
    source: Filter::OneOf(&target()),
    to: Some(Recipients::Players(Players::You)),
    combat: None,
};

pub static CARD: CardDef = Printed::ShimianNightStalker
    .abilities(
        &[Ability::activated(Cost::of(mana("{B}"), &[CostPart::TAP]))
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[Filter::Types(Types::CREATURE), Filter::Attacking]),
            ))
            .effect(&Effect::ReplaceDamage {
                matching: &BY_TARGET_TO_YOU,
                rewrite: Rewrite::DealtTo(this()),
                duration: Duration::EndOfTurn,
            })],
    )
    .card();
