// Generated from the card store by `just card header`: notes go below the end marker.
//! Corrosive Gale {X}{G/P}
//! Sorcery
//!
//! ({G/P} can be paid with either {G} or 2 life.)
//! Corrosive Gale deals X damage to each creature with flying.
// End of the generated card header.
// Provisional (unread 27b5c34b682c, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::CorrosiveGale
    .abilities(&[Ability::spell().effect(&Effect::DealDamage {
        to: Recipients::Permanents(permanents(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Keywords(Keywords::FLYING),
        ]))),
        amount: Amount::X,
    })])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("life pays the Phyrexian symbol when X uses all the mana")
                .interaction(&[Card::StormCrow])
                .hand(P0, &[Card::CorrosiveGale])
                .battlefield(P0, &[Card::Forest, Card::Island])
                .battlefield(P1, &[Card::StormCrow])
                .actions(&[
                    ME.casts(Card::CorrosiveGale),
                    ME.x(2),
                    Resolve,
                    ME.life(18),
                    THEM.has(Zone::Graveyard, Card::StormCrow, 1),
                ]),
        ];
}
