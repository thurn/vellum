// Generated from the card store by `just card header`: notes go below the end marker.
//! Lorthos, the Tidemaker {5}{U}{U}{U}
//! Legendary Creature — Octopus, 8/8
//!
//! Whenever Lorthos attacks, you may pay {8}. If you do, tap up to eight target permanents. Those
//! permanents don't untap during their controllers' next untap steps.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::LorthosTheTidemaker
    .abilities(&[Ability::triggered(&Trigger::ATTACKS)
        .target(&TargetSpec::up_to(8, TargetKind::Permanent, Filter::Any))
        .effect(&sequence(&[
            may_pay(you(), mana("{8}")),
            if_then(
                if_you_do(),
                &sequence(&[Effect::Tap(target()), skip_next_untap(target())]),
            ),
        ]))])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::That(ReferenceNoun::Permanent))])])
    .card();
