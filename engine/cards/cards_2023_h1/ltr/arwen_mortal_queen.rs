// Generated from the card store by `just card header`: notes go below the end marker.
//! Arwen, Mortal Queen {1}{G}{W}
//! Legendary Creature — Elf Noble, 2/2
//!
//! Arwen enters with an indestructible counter on her.
//! {1}, Remove an indestructible counter from Arwen: Another target creature gains indestructible
//! until end of turn. Put a +1/+1 counter and a lifelink counter on that creature and a +1/+1
//! counter and a lifelink counter on Arwen.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ArwenMortalQueen
    .abilities(&[
        Ability::replacing(&Replacement::enters_with_counters(
            CounterKind::Indestructible,
            &Amount::Fixed(1),
        )),
        Ability::activated(Cost::of(
            mana("{1}"),
            &[CostPart::remove(CounterKind::Indestructible)],
        ))
        .target(&TargetSpec::creature().other())
        .effect(&sequence(&[
            modify(
                target(),
                &[Modification::AddKeywords(Keywords::INDESTRUCTIBLE)],
                Duration::EndOfTurn,
            ),
            add_counters(target(), CounterKind::PlusOne, 1),
            add_counters(target(), CounterKind::Lifelink, 1),
            add_counters(this(), CounterKind::PlusOne, 1),
            add_counters(this(), CounterKind::Lifelink, 1),
        ])),
    ])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::It)])])
    .card();
