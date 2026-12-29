// Generated from the card store by `just card header`: notes go below the end marker.
//! Tresserhorn's Lord, Returned {2}{U}{B}{R}
//! Legendary Creature — Zombie Noble, 10/4
//!
//! Trample, indestructible
//! When Tresserhorn's Lord enters, sacrifice him unless you sacrifice three creatures, pay 3 life,
//! and have target opponent draw three cards.
//! Whenever you sacrifice a creature, draw a card.
// End of the generated card header.
// Provisional (oracle-gap, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static UNLESS_COST: Cost = Cost::of_parts(&[
    CostPart::sacrifice_n(Filter::Types(Types::CREATURE), 3),
    CostPart::Life(3),
    CostPart::TargetOpponentDraws(3),
]);

pub static CARD: CardDef = Printed::TresserhornsLordReturned
    .keywords(Keywords::TRAMPLE.union(Keywords::INDESTRUCTIBLE))
    .abilities(&[
        Ability::triggered(&Trigger::of(
            vellum_card::TriggerEvent::Enters,
            vellum_card::trigger::Subject::This,
        ))
        .target(&TargetSpec::opponent())
        .effect(&unless(&sacrifice(this()), you(), UNLESS_COST)),
        Ability::triggered(&Trigger::sacrifices(
            Players::You,
            vellum_card::trigger::Subject::A(Filter::Types(Types::CREATURE)),
        ))
        .effect(&draw(you(), 1)),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const LORD: &str = Card::TresserhornsLordReturned;
    const BEARS: &str = Card::GrizzlyBears;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("declining Tresserhorn's Lord sacrifices it and opponent draws 0")
            .battlefield(
                P0,
                &[
                    BEARS,
                    BEARS,
                    BEARS,
                    Card::Swamp,
                    Card::Island,
                    Card::Mountain,
                    Card::Swamp,
                    Card::Swamp,
                ],
            )
            .hand(P0, &[LORD])
            .actions(&[
                ME.casts(LORD),
                Resolve,
                Resolve,
                ME.no(),
                ME.controls(LORD, 0),
                ME.life(20),
                THEM.has_cards(Zone::Hand, 0),
            ]),
        Scenario::new("unable to sacrifice three creatures sacrifices Tresserhorn's Lord")
            .battlefield(
                P0,
                &[
                    BEARS,
                    Card::Swamp,
                    Card::Island,
                    Card::Mountain,
                    Card::Swamp,
                    Card::Swamp,
                ],
            )
            .hand(P0, &[LORD])
            .actions(&[
                ME.casts(LORD),
                Resolve,
                Resolve,
                ME.controls(LORD, 0),
                ME.life(20),
                THEM.has_cards(Zone::Hand, 0),
            ]),
    ];
}
