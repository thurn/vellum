// Generated from the card store by `just card header`: notes go below the end marker.
//! Bretagard Stronghold
//! Land
//!
//! This land enters tapped.
//! {T}: Add {G}.
//! {G}{W}{W}, {T}, Sacrifice this land: Put a +1/+1 counter on each of up to two target creatures
//! you control. They gain vigilance and lifelink until end of turn. Activate only as a sorcery.
// End of the generated card header.
// Provisional (unread a06e87bf0566, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BretagardStronghold
    .abilities(&[
        Ability::replacing(&Replacement::ENTERS_TAPPED),
        Ability::tap_for_mana(ManaSet::one(ManaColor::Green)),
        Ability::activated(Cost::of(
            mana("{G}{W}{W}"),
            &[CostPart::TAP, CostPart::SACRIFICE],
        ))
        .as_a_sorcery()
        .target(&TargetSpec::up_to(
            2,
            TargetKind::Permanent,
            Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
        ))
        .effect(&sequence(&[
            add_counters(target(), CounterKind::PlusOne, 1),
            modify(
                target(),
                &[Modification::AddKeywords(
                    Keywords::VIGILANCE.union(Keywords::LIFELINK),
                )],
                Duration::EndOfTurn,
            ),
        ])),
    ])
    .card();
