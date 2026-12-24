// Generated from the card store by `just card header`: notes go below the end marker.
//! Crawling Barrens
//! Land
//!
//! {T}: Add {C}.
//! {4}: Put two +1/+1 counters on this land. Then you may have it become a 0/0 Elemental creature
//! until end of turn. It's still a land.
// End of the generated card header.
// Provisional (proof, oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CrawlingBarrens
    .abilities(&[
        Ability::tap_for_mana(ManaSet::one(ManaColor::Colorless)),
        Ability::activated(Cost::mana(ManaCost::generic(4))).effect(&sequence(&[
            add_counters(this(), CounterKind::PlusOne, 2),
            may(
                you(),
                &modify(
                    this(),
                    &[
                        Modification::AddTypes(Types::CREATURE),
                        Modification::SetBasePt(&Amount::Fixed(0), &Amount::Fixed(0)),
                        Modification::SetSubtype(Subtype::Elemental),
                    ],
                    Duration::EndOfTurn,
                ),
            ),
        ])),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
