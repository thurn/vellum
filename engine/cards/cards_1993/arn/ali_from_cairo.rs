// Generated from the card store by `just card header`: notes go below the end marker.
//! Ali from Cairo {2}{R}{R}
//! Creature — Human, 0/1
//!
//! Damage that would reduce your life total to less than 1 reduces it to 1 instead.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AliFromCairo
    .abilities(&[Ability::replacing(&Replacement::damage_life_floor(1))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const ALI: &str = Card::AliFromCairo;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("Lethal damage to you and to it at once still leaves you at 1 life")
                .interaction(&[Card::Earthquake])
                .life(P0, 3)
                .battlefield(
                    P0,
                    &[
                        ALI,
                        Card::Mountain,
                        Card::Mountain,
                        Card::Mountain,
                        Card::Mountain,
                        Card::Mountain,
                        Card::Mountain,
                    ],
                )
                .hand(P0, &[Card::Earthquake])
                .actions(&[
                    ME.casts(Card::Earthquake),
                    ME.x(5),
                    Resolve,
                    ME.life(1),
                    THEM.life(15),
                    ME.has(Zone::Graveyard, ALI, 1),
                ]),
        ];
}
