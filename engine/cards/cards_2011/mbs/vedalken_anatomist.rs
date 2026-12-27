// Generated from the card store by `just card header`: notes go below the end marker.
//! Vedalken Anatomist {2}{U}
//! Creature — Phyrexian Vedalken Wizard, 1/2
//!
//! {2}{U}, {T}: Put a -1/-1 counter on target creature. You may tap or untap that creature.
// End of the generated card header.
// Provisional (unread 9dbcaccb9987, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::VedalkenAnatomist
    .abilities(&[
        Ability::activated(Cost::of(mana("{2}{U}"), &[CostPart::TAP]))
            .target(&TargetSpec::creature())
            .effect(&sequence(&[
                add_counters(target(), CounterKind::MinusOne, 1),
                may(
                    you(),
                    &if_else(
                        Condition::Is(target(), Filter::Tapped),
                        &Effect::Untap(target()),
                        &Effect::Tap(target()),
                    ),
                ),
            ])),
    ])
    .wordings(&[Wording::of(0).refers(&[(0, Reference::That(ReferenceNoun::Creature))])])
    .card();
