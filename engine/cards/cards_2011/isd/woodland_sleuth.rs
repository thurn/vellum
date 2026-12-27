// Generated from the card store by `just card header`: notes go below the end marker.
//! Woodland Sleuth {3}{G}
//! Creature — Human Scout, 2/3
//!
//! Morbid — When this creature enters, if a creature died this turn, return a creature card at
//! random from your graveyard to your hand.
// End of the generated card header.
// Provisional (no-oracle, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::WoodlandSleuth
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .only_if(&Condition::Compare(
            Amount::Tally(Players::EachPlayer, Tally::CreaturesDied, Span::ThisTurn),
            Comparison::AtLeast,
            Amount::Fixed(1),
        ))
        .effect(&sequence(&[
            choose_at_random(cards_in(
                Zone::Graveyard,
                &you(),
                Filter::Types(Types::CREATURE),
            )),
            return_to_hand(those()),
        ]))])
    .flavor_words(&[FlavorWord::new(0, "Morbid")])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[Scenario::setup()
        .titled("Woodland Sleuth returns a creature card after a creature died")
        .interaction(&[Card::LightningBolt, Card::SavannahLions])
        .hand(P0, &[Card::LightningBolt, Card::WoodlandSleuth])
        .battlefield(
            P0,
            &[
                Card::Mountain,
                Card::Forest,
                Card::Forest,
                Card::Forest,
                Card::Forest,
            ],
        )
        .battlefield(P1, &[Card::SavannahLions])
        .graveyard(P0, &[Card::SavannahLions])
        .actions(&[
            ME.casts(Card::LightningBolt),
            ME.targets(Card::SavannahLions),
            Resolve,
            ME.casts(Card::WoodlandSleuth),
            Resolve,
            Resolve,
            ME.has(Zone::Hand, Card::SavannahLions, 1),
        ])];
}
