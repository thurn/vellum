// Generated from the card store by `just card header`: notes go below the end marker.
//! Raging Ravine
//! Land
//!
//! This land enters tapped.
//! {T}: Add {R} or {G}.
//! {2}{R}{G}: Until end of turn, this land becomes a 3/3 red and green Elemental creature with
//! "Whenever this creature attacks, put a +1/+1 counter on it." It's still a land.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RagingRavine
    .abilities(&[
        Ability::replacing(&Replacement::ENTERS_TAPPED),
        Ability::tap_for_mana(ManaSet {
            colors: 0b01_1000,
            amount: 1,
        }),
        Ability::activated(Cost::mana(mana("{2}{R}{G}"))).effect(&modify(
            this(),
            &[
                Modification::SetBasePt(&Amount::Fixed(3), &Amount::Fixed(3)),
                Modification::SetColors(Colors::RED.union(Colors::GREEN)),
                Modification::AddTypes(Types::CREATURE),
                Modification::AddSubtype(Subtype::Elemental),
                Modification::grant(0),
            ],
            Duration::EndOfTurn,
        )),
    ])
    .wordings(&[Wording::of(2).refers(&[
        (1, Reference::Name),
        (2, Reference::It),
        (3, Reference::It),
    ])])
    .grants(&[whenever_attacks(&add_counters(
        this(),
        CounterKind::PlusOne,
        1,
    ))])
    .card();
