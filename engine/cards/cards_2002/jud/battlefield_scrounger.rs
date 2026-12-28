// Generated from the card store by `just card header`: notes go below the end marker.
//! Battlefield Scrounger {3}{G}{G}
//! Creature — Centaur, 3/3
//!
//! Threshold — Put three cards from your graveyard on the bottom of your library: This creature
//! gets +3/+3 until end of turn. Activate only once each turn and only if there are seven or more
//! cards in your graveyard.
// End of the generated card header.
// Provisional (proof, oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BattlefieldScrounger
    .abilities(&[Ability::activated(Cost::of_parts(&[CostPart::Chosen(
        CostAction::Bottom,
        Chosen {
            zone: Zone::Graveyard,
            filter: Filter::Any,
            other: false,
            measure: Measure::Count(3),
        },
    )]))
    .once_each_turn()
    .only_if(&Condition::Compare(
        Amount::Count(&graveyard_of(&Players::You)),
        Comparison::AtLeast,
        Amount::Fixed(7),
    ))
    .effect(&modify(
        this(),
        &[Modification::ModifyPt(3, 3)],
        Duration::EndOfTurn,
    ))])
    .flavor_words(&[FlavorWord::new(0, "Threshold")])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new(
                "The three cards leave the graveyard together, so Teval makes one Zombie",
            )
            .interaction(&[Card::TevalTheBalancedScale])
            .battlefield(
                P0,
                &[Card::BattlefieldScrounger, Card::TevalTheBalancedScale],
            )
            .graveyard(P0, &[Card::Forest; 7])
            .actions(&[
                ME.activates(Card::BattlefieldScrounger, 0),
                Resolve,
                Resolve,
                ME.controls(Token::ZombieDruidToken.name, 1),
            ]),
        ];
}
