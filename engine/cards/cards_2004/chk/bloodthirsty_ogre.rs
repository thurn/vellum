// Generated from the card store by `just card header`: notes go below the end marker.
//! Bloodthirsty Ogre {2}{B}
//! Creature — Ogre Warrior Shaman, 3/1
//!
//! {T}: Put a devotion counter on this creature.
//! {T}: Target creature gets -X/-X until end of turn, where X is the number of devotion counters on
//! this creature. Activate only if you control a Demon.
// End of the generated card header.
// Provisional (unread 6eb4226615ae, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BloodthirstyOgre
    .abilities(&[
        Ability::activated(Cost::TAP).effect(&add_counters(this(), CounterKind::Devotion, 1)),
        Ability::activated(Cost::TAP)
            .only_if(&Condition::Compare(
                Amount::Count(&permanents(Filter::All(&[
                    Filter::Subtype(Subtype::Demon),
                    Filter::Whose(&Players::You),
                    Filter::InZone(Zone::Battlefield),
                ]))),
                Comparison::AtLeast,
                Amount::Fixed(1),
            ))
            .where_x()
            .target(&TargetSpec::creature())
            .effect(&modify(
                target(),
                &[Modification::minus_pt_by(
                    &Amount::Counters(Objects::This, CounterKind::Devotion),
                    &Amount::Counters(Objects::This, CounterKind::Devotion),
                )],
                Duration::EndOfTurn,
            )),
    ])
    .card();
