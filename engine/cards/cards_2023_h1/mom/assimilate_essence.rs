// Generated from the card store by `just card header`: notes go below the end marker.
//! Assimilate Essence {1}{U}
//! Instant
//!
//! Counter target creature or battle spell unless its controller pays {4}. If they do, you incubate
//! 2. (Create an Incubator token with two +1/+1 counters on it and "{2}: Transform this token." It
//! transforms into a 0/0 Phyrexian artifact creature.)
// End of the generated card header.
// Provisional (unread 9d5ae583a333, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AssimilateEssence
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::Spell,
            Filter::AnyOf(&[Filter::Types(Types::CREATURE), Filter::Types(Types::BATTLE)]),
        ))
        .effect(&sequence(&[
            unless_its_controller_pays(&counter(target()), mana("{4}")),
            if_then(
                Condition::Did,
                &Effect::Keyword(&crate::tokens::incubate(Amount::Fixed(2))),
            ),
        ]))])
    .card()
    .creating(&[&crate::tokens::INCUBATOR]);
