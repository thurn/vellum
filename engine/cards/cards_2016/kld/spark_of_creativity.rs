// Generated from the card store by `just card header`: notes go below the end marker.
//! Spark of Creativity {R}
//! Sorcery
//!
//! Choose target creature. Exile the top card of your library. You may have Spark of Creativity
//! deal damage to that creature equal to the exiled card's mana value. If you don't, you may play
//! that card until end of turn.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SparkOfCreativity
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&sequence(&[
            exile(top_of_library(&Players::You, 1)),
            may(
                you(),
                &Effect::DealDamage {
                    to: Recipients::Permanents(target()),
                    amount: Amount::ManaValue(those()),
                },
            ),
            if_then(
                Condition::Not(&Condition::Did),
                &permit_cast(
                    you(),
                    Objects::ExiledThisWay,
                    Duration::EndOfTurn,
                    CastTerms::PLAIN.played(),
                ),
            ),
        ]))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const SPARK: &str = Card::SparkOfCreativity;

    pub const SCENARIOS: &[Scenario] = &[
        // A land has mana value 0. Its owner chose to have the damage dealt, so "if you don't"
        // is false though no damage was dealt ([CR 118.12]), and the land can't be played.
        //
        // [CR 118.12]: https://yawgatog.com/resources/magic-rules/#R11812
        Scenario::new("choosing to deal 0 damage gives up playing the exiled land")
            .battlefield(P0, &[Card::Mountain, Prop::Vanilla])
            .hand(P0, &[SPARK, Card::Plains])
            .library(P0, &[Card::Forest, Card::Island])
            .actions(&[
                ME.casts(SPARK),
                Resolve,
                ME.yes(),
                ME.has(Zone::Exile, Card::Forest, 1),
                // To pass, or to play the Plains in hand.
                ME.deciding(DecisionKind::Priority, 2),
            ]),
        Scenario::new("declining the damage lets the exiled land be played")
            .battlefield(P0, &[Card::Mountain, Prop::Vanilla])
            .hand(P0, &[SPARK])
            .library(P0, &[Card::Forest, Card::Island])
            .actions(&[
                ME.casts(SPARK),
                Resolve,
                ME.no(),
                ME.plays(Card::Forest),
                ME.controls(Card::Forest, 1),
            ]),
    ];
}
