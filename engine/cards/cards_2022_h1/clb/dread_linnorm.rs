// Generated from the card store by `just card header`: notes go below the end marker.
//! Dread Linnorm {6}{G}
//! Creature — Snake Dragon, 7/6
//!
//! This creature can't be blocked by creatures with power 3 or less.
//!
//! Scale Deflection {3}{G}
//! Instant — Adventure
//!
//! Put two +1/+1 counters on target creature and untap it. It gains hexproof until end of turn.
//! (Then exile this card. You may cast the creature later from exile.)
// End of the generated card header.
// Phase draft 31ac8a6b958d: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = card_with_shape(
    Card::DreadLinnorm,
    PrintedShape::DreadLinnorm,
    &[
        Printed::DreadLinnorm.abilities(&[Ability::rule_change(&blocked_by(
            Objects::This,
            BlockedBy::Matching(&power_at_most(3)),
        ))]),
        Printed::ScaleDeflection.abilities(&[Ability::spell()
            .target(&TargetSpec::creature())
            .effect(&sequence(&[
                add_counters(target(), CounterKind::PlusOne, 2),
                Effect::Untap(target()),
                modify(
                    target(),
                    &[Modification::AddKeywords(Keywords::HEXPROOF)],
                    Duration::EndOfTurn,
                ),
            ]))]),
    ],
);
