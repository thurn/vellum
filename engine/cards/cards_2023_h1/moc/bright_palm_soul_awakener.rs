// Generated from the card store by `just card header`: notes go below the end marker.
//! Bright-Palm, Soul Awakener {1}{R}{G}{W}
//! Legendary Creature — Fox Shaman, 4/3
//!
//! Backup 1 (When this creature enters, put a +1/+1 counter on target creature. If that's another
//! creature, it gains the following ability until end of turn.)
//! Whenever this creature attacks, double the number of +1/+1 counters on target creature. That
//! creature can't be blocked by creatures with power 2 or less this turn.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// Printed below backup, so backup grants it (`Face::grants`).
const ATTACK: Ability = Ability::triggered(&Trigger::ATTACKS)
    .target(&TargetSpec::creature())
    .effect(&sequence(&[
        double_counters(target(), CounterKind::PlusOne),
        change_rule(
            &blocked_by(target(), BlockedBy::Matching(&power_at_most(2))),
            Duration::EndOfTurn,
        ),
    ]));

pub static CARD: CardDef = Printed::BrightPalmSoulAwakener
    .abilities(&[
        backup(&sequence(&backup_effects(1, &[Modification::grant(0)]))),
        ATTACK,
    ])
    .grants(&[ATTACK])
    .wordings(&[Wording::of(1).refers(&[(1, Reference::That(ReferenceNoun::Creature))])])
    .card();
