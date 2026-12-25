// Generated from the card store by `just card header`: notes go below the end marker.
//! Restless Bivouac
//! Land
//!
//! This land enters tapped.
//! {T}: Add {R} or {W}.
//! {1}{R}{W}: This land becomes a 2/2 red and white Ox creature until end of turn. It's still a
//! land.
//! Whenever this land attacks, put a +1/+1 counter on target creature you control.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RestlessBivouac
    .abilities(&[
        Ability::replacing(&Replacement::ENTERS_TAPPED),
        Ability::tap_for_mana(ManaSet {
            colors: 0b00_1001,
            amount: 1,
        }),
        Ability::activated(Cost::mana(mana("{1}{R}{W}"))).effect(&modify(
            this(),
            &[
                Modification::SetBasePt(&Amount::Fixed(2), &Amount::Fixed(2)),
                Modification::SetColors(Colors::RED.union(Colors::WHITE)),
                Modification::AddTypes(Types::CREATURE),
                Modification::AddSubtype(Subtype::Ox),
            ],
            Duration::EndOfTurn,
        )),
        Ability::triggered(&Trigger::ATTACKS)
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
            ))
            .effect(&add_counters(target(), CounterKind::PlusOne, 1)),
    ])
    .wordings(&[Wording::of(2).refers(&[(1, Reference::It)])])
    .card();
