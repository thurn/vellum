// Generated from the card store by `just card header`: notes go below the end marker.
//! In Search of Greatness {G}{G}
//! Enchantment
//!
//! At the beginning of your upkeep, you may cast a permanent spell from your hand with mana value
//! equal to 1 plus the greatest mana value among other permanents you control without paying its
//! mana cost. If you don't, scry 1.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "1 plus the greatest mana value among other permanents you control".
const ONE_MORE_THAN_THE_GREATEST: Amount = Amount::Plus(
    1,
    &Amount::Greatest(Stat::ManaValue, &Objects::Other(&permanents(yours()))),
);

pub static CARD: CardDef = Printed::InSearchOfGreatness
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You)).effect(&sequence(&[
            may_cast_on(
                you(),
                cards_in(Zone::Hand, &you(), Filter::Any),
                &CastTerms::FREE.spells(&Filter::All(&[
                    Filter::Types(Types::PERMANENT),
                    Filter::stat(
                        Stat::ManaValue,
                        Comparison::Equal,
                        StatValue::Amount(&ONE_MORE_THAN_THE_GREATEST),
                    ),
                ])),
            ),
            if_then(Condition::Not(&Condition::Did), &scry(you(), 1)),
        ])),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const SEARCH: &str = Card::InSearchOfGreatness;
    const BEARS: &str = Prop::GreenCreature;
    const COURSER: &str = Card::CentaurCourser;
    const GIANT: &str = Card::HillGiant;
    const LIBRARY: &[&str] = &[Card::Plains, Card::Swamp];

    pub const SCENARIOS: &[Scenario] = &[
        // Its controller's greatest other mana value is 2, so of 2, 3 and 4 only the Courser's 3
        // passes. The opponent's Giant is not counted.
        Scenario::new("the free spell has exactly one more mana value than the greatest permanent")
            .interaction(&[COURSER, GIANT])
            .at(2, P1, TurnStep::End)
            .battlefield(P0, &[SEARCH, BEARS])
            .battlefield(P1, &[GIANT])
            .hand(P0, &[BEARS, COURSER, GIANT])
            .library(P0, LIBRARY)
            .actions(&[
                advance_to(3, TurnStep::Upkeep),
                Resolve,
                ME.deciding(DecisionKind::CastOffer, 2),
                ME.chooses(DecisionKind::CastOffer, COURSER),
                Resolve,
                ME.controls(COURSER, 1),
                ME.library_top(LIBRARY),
            ]),
        // The enchantment, whose own mana value is 2, is not another permanent.
        Scenario::new("with no other permanent the spell has mana value 1")
            .interaction(&[COURSER, Card::SavannahLions])
            .at(2, P1, TurnStep::End)
            .battlefield(P0, &[SEARCH])
            .hand(P0, &[Card::SavannahLions, BEARS, COURSER])
            .library(P0, LIBRARY)
            .actions(&[
                advance_to(3, TurnStep::Upkeep),
                Resolve,
                ME.deciding(DecisionKind::CastOffer, 2),
                ME.chooses(DecisionKind::CastOffer, Card::SavannahLions),
                Resolve,
                ME.controls(Card::SavannahLions, 1),
            ]),
        Scenario::new("a player who casts nothing scries 1")
            .interaction(&[COURSER])
            .at(2, P1, TurnStep::End)
            .battlefield(P0, &[SEARCH, BEARS])
            .hand(P0, &[COURSER])
            .library(P0, LIBRARY)
            .actions(&[
                advance_to(3, TurnStep::Upkeep),
                Resolve,
                ME.answers(DecisionKind::CastOffer, Pick::Pass),
                ME.picks_up_to(Card::Plains),
                // Plains went to the bottom, so the turn's draw is the Swamp.
                ME.has(Zone::Hand, Card::Swamp, 1),
                ME.library_top(&[Card::Plains]),
                ME.has(Zone::Hand, COURSER, 1),
            ]),
        // Counterspell has the mana value but is no permanent spell, and an Endless One cast
        // for free has an X of 0.
        Scenario::new("an instant and a spell with X in its cost are not offered")
            .interaction(&[Card::EndlessOne])
            .at(2, P1, TurnStep::End)
            .battlefield(P0, &[SEARCH, Card::SavannahLions])
            .hand(P0, &[Prop::Instant, Card::EndlessOne])
            .library(P0, LIBRARY)
            .actions(&[
                advance_to(3, TurnStep::Upkeep),
                Resolve,
                // Nothing can be cast, so the scry comes at once.
                ME.picks_up_to(Card::Plains),
                // Plains went to the bottom, so the turn's draw is the Swamp.
                ME.has(Zone::Hand, Card::Swamp, 1),
                ME.library_top(&[Card::Plains]),
                ME.has(Zone::Hand, Prop::Instant, 1),
                ME.has(Zone::Hand, Card::EndlessOne, 1),
            ]),
    ];
}
