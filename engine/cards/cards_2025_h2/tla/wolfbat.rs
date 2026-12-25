// Generated from the card store by `just card header`: notes go below the end marker.
//! Wolfbat {2}{B}
//! Creature — Wolf Bat, 2/2
//!
//! Flying
//! Whenever you draw your second card each turn, you may pay {B}. If you do, return this card from
//! your graveyard to the battlefield with a finality counter on it. (If a creature with a finality
//! counter on it would die, exile it instead.)
// End of the generated card header.
// Provisional (proof, rulings, sampled): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Wolfbat
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::triggered(&const { Trigger::draws_nth(Players::You, 2) })
            .in_zones(ZoneSet::GRAVEYARD)
            .effect(&sequence(&[
                may_pay(you(), mana("{B}")),
                if_then(
                    if_you_do(),
                    &put_onto_battlefield(&PutOnto {
                        objects: this(),
                        under: Some(Players::You),
                        tapped: false,
                        linked: false,
                        attacking: None,
                        counters: &[(CounterKind::Finality, Amount::Fixed(1))],
                        changed: &[],
                        attacking_if: None,
                        counters_if: None,
                    }),
                ),
            ])),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const WOLFBAT: &str = Card::Wolfbat;

    pub const SCENARIOS: &[Scenario] = &[
        // Brainstorm draws three cards, so the second one drawn this turn is among them.
        Scenario::new("the second card drawn lets Wolfbat return with a finality counter")
            .interaction(&[Card::Brainstorm])
            .at(1, P0, TurnStep::PrecombatMain)
            .battlefield(P0, &[Card::Island, Card::Swamp])
            .hand(P0, &[Card::Brainstorm])
            .graveyard(P0, &[WOLFBAT])
            .library(P0, &[Card::Island, Card::Island, Card::Island])
            .actions(&[
                ME.casts(Card::Brainstorm),
                Resolve,
                Resolve,
                ME.yes(),
                ME.controls(WOLFBAT, 1),
                ME.counters(WOLFBAT, CounterKind::Finality, 1),
            ]),
    ];
}
