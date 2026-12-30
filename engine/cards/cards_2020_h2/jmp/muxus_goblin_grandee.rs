// Generated from the card store by `just card header`: notes go below the end marker.
//! Muxus, Goblin Grandee {4}{R}{R}
//! Legendary Creature — Goblin Noble, 4/4
//!
//! When Muxus enters, reveal the top six cards of your library. Put all Goblin creature cards with
//! mana value 5 or less from among them onto the battlefield and the rest on the bottom of your
//! library in a random order.
//! Whenever Muxus attacks, it gets +1/+1 until end of turn for each other Goblin you control.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MuxusGoblinGrandee
    .abilities(&[
        when_enters(&Effect::Dig {
            player: you(),
            library: None,
            look: Amount::Fixed(6),
            take: Taken::RevealAllMatching {
                filter: Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Subtype(Subtype::Goblin),
                    mana_value_at_most(5),
                ]),
                to: PutTo::Battlefield { tapped: false },
            },
            top: 0,
            top_optional: false,
            rest: LibraryRest::Bottom(LibraryOrder::Random),
        }),
        whenever_attacks(&modify(
            this(),
            &[Modification::plus_pt_by(
                &Amount::Count(&Objects::Other(&permanents(Filter::All(&[
                    Filter::Subtype(Subtype::Goblin),
                    Filter::Whose(&Players::You),
                ])))),
                &Amount::Count(&Objects::Other(&permanents(Filter::All(&[
                    Filter::Subtype(Subtype::Goblin),
                    Filter::Whose(&Players::You),
                ])))),
            )],
            Duration::EndOfTurn,
        )),
    ])
    .wordings(&[
        Wording::of(0).refers(&[(1, Reference::It)]),
        Wording::of(1).refers(&[(1, Reference::It)]),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
