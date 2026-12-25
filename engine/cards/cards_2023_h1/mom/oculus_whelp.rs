// Generated from the card store by `just card header`: notes go below the end marker.
//! Oculus Whelp {3}{U}
//! Creature — Phyrexian Dragon, 3/2
//!
//! Flying
//! As long as you control a transformed permanent, this creature has "When this creature dies, draw
//! a card."
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::OculusWhelp
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::static_ability(&LayerSpec {
        affected: Objects::This,
        condition: Some(Condition::Compare(
            Amount::Count(&permanents(Filter::All(&[
                Filter::Transformed,
                Filter::Whose(&Players::You),
            ]))),
            Comparison::AtLeast,
            Amount::Fixed(1),
        )),
        modifications: &[Modification::grant(0)],
    })])
    .grants(&[Ability::triggered(&Trigger::DIES).effect(&draw(you(), 1))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const WHELP: &str = Card::OculusWhelp;
    const WRATH: &str = Card::WrathOfGod;

    pub const SCENARIOS: &[Scenario] = &[
        // The ability is read as it last was on the battlefield (see CR 603.10a).
        Scenario::new("dying together with the transformed permanent still draws a card")
            .interaction(&[WRATH, Card::InvasionOfErgamon])
            .battlefield(
                P0,
                &[
                    WHELP,
                    Card::Plains,
                    Card::Plains,
                    Card::Plains,
                    Card::Plains,
                ],
            )
            .permanents(P0, &[Permanent::new(Card::InvasionOfErgamon).transformed()])
            .hand(P0, &[WRATH])
            .library(P0, &[Card::Island, Card::Island])
            .actions(&[
                ME.casts(WRATH),
                Resolve,
                Resolve,
                ME.has(Zone::Hand, Card::Island, 1),
            ]),
    ];
}
