// Generated from the card store by `just card header`: notes go below the end marker.
//! Loamcrafter Faun {2}{G}
//! Creature — Satyr Druid, 3/3
//!
//! When this creature enters, you may discard one or more land cards. When you do, return up to
//! that many target nonland permanent cards from your graveyard to your hand.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::LoamcrafterFaun
    .abilities(&[
        when_enters(&sequence(&[
            may_choose_hidden(
                you(),
                cards_in(Zone::Hand, &you(), land()),
                Prompt::new(Purpose::Discard).most(u16::MAX),
            ),
            discard_cards(those()),
            reflexive_carrying(if_you_do(), 1, &Amount::ThatMany),
        ])),
        Ability::triggered(&Trigger::REFLEXIVE)
            .target(&TargetSpec::up_to_carried(
                TargetKind::GraveyardCard,
                Filter::All(&[
                    Filter::Not(&Filter::Types(Types::LAND)),
                    Filter::Types(Types::PERMANENT),
                    Filter::Whose(&Players::You),
                ]),
            ))
            .effect(&return_to_hand(target())),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const FAUN: &str = Card::LoamcrafterFaun;

    /// The Faun, two lands and an instant in hand, and two nonland permanent cards, an instant and
    /// a land in the graveyard.
    const fn cast(title: &'static str) -> Scenario {
        Scenario::new(title)
            .hand(P0, &[FAUN, Card::Swamp, Card::Swamp, Prop::Instant])
            .graveyard(
                P0,
                &[Prop::Vanilla, Prop::Artifact, Prop::Removal, Card::Plains],
            )
            .battlefield(P0, &[Card::Forest; 3])
    }

    pub const SCENARIOS: &[Scenario] = &[
        cast("two lands discarded return two nonland permanent cards").actions(&[
            ME.casts(FAUN),
            Resolve,
            Resolve,
            ME.picks_up_to(Card::Swamp),
            ME.picks_up_to(Card::Swamp),
            ME.has(Zone::Graveyard, Card::Swamp, 2),
            ME.deciding(DecisionKind::TargetCount, 3),
            ME.target_count(2),
            ME.targets(Prop::Vanilla),
            Resolve,
            ME.has(Zone::Hand, Prop::Vanilla, 1),
            ME.has(Zone::Hand, Prop::Artifact, 1),
            ME.has(Zone::Hand, Prop::Instant, 1),
        ]),
        cast("one land discarded returns one card").actions(&[
            ME.casts(FAUN),
            Resolve,
            Resolve,
            ME.picks_up_to(Card::Swamp),
            ME.done_picking(),
            ME.deciding(DecisionKind::TargetCount, 2),
            ME.target_count(1),
            ME.targets(Prop::Artifact),
            Resolve,
            ME.has(Zone::Hand, Prop::Artifact, 1),
            ME.has(Zone::Graveyard, Prop::Vanilla, 1),
        ]),
        cast("no land discarded triggers nothing").actions(&[
            ME.casts(FAUN),
            Resolve,
            Resolve,
            ME.done_picking(),
            stack(0),
            ME.has(Zone::Hand, Card::Swamp, 2),
        ]),
    ];
}
