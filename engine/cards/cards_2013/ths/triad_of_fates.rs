// Generated from the card store by `just card header`: notes go below the end marker.
//! Triad of Fates {2}{W}{B}
//! Legendary Creature — Human Wizard, 3/3
//!
//! {1}, {T}: Put a fate counter on another target creature.
//! {W}, {T}: Exile target creature that has a fate counter on it, then return it to the battlefield
//! under its owner's control.
//! {B}, {T}: Exile target creature that has a fate counter on it. Its controller draws two cards.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "Target creature that has a fate counter on it."
const FATED: TargetSpec = TargetSpec::one(
    TargetKind::Permanent,
    Filter::All(&[
        Filter::Types(Types::CREATURE),
        Filter::WithCounter(Some(CounterKind::Fate)),
    ]),
);

pub static CARD: CardDef = Printed::TriadOfFates
    .abilities(&[
        Ability::activated(Cost::of(mana("{1}"), &[CostPart::TAP]))
            .target(
                &TargetSpec::one(TargetKind::Permanent, Filter::Types(Types::CREATURE)).other(),
            )
            .effect(&add_counters(target(), CounterKind::Fate, 1)),
        Ability::activated(Cost::of(mana("{W}"), &[CostPart::TAP]))
            .target(&FATED)
            .effect(&sequence(&[
                exile(target()),
                return_to_battlefield(those()),
            ])),
        Ability::activated(Cost::of(mana("{B}"), &[CostPart::TAP]))
            .target(&FATED)
            .effect(&sequence(&[
                exile(target()),
                draw(controller_of(target()), 2),
            ])),
    ])
    .card();
