// Generated from the card store by `just card header`: notes go below the end marker.
//! Synthesis Pod {3}{U/P}
//! Artifact
//!
//! ({U/P} can be paid with either {U} or 2 life.)
//! {1}{U/P}, {T}, Exile a spell you control: Target opponent reveals cards from the top of their
//! library until they reveal a card with mana value equal to 1 plus the exiled spell's mana value.
//! Exile that card, then that player shuffles. You may cast that exiled card without paying its
//! mana cost.
// End of the generated card header.
// Provisional (oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const VALUE: Amount = Amount::Plus(1, &Amount::ManaValue(Objects::Paid(CostAction::Exile)));

pub static CARD: CardDef = Printed::SynthesisPod
    .abilities(&[Ability::activated(Cost::of(
        mana("{U/P}{1}"),
        &[CostPart::TAP, CostPart::exile(1, Zone::Stack, Filter::Any)],
    ))
    .target(&TargetSpec::opponent())
    .effect(&sequence(&[
        reveal_until(
            target_player(),
            Filter::stat(
                Stat::ManaValue,
                Comparison::Equal,
                StatValue::Amount(&VALUE),
            ),
        ),
        exile(Objects::LastOfThose),
        shuffle(target_player()),
        may_cast_free(you(), Objects::ExiledThisWay),
    ]))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const POD: &str = Card::SynthesisPod;
    const CREATURE: &str = Prop::Flier;
    const RESPONSE: &str = Prop::Instant;
    const DECOY: &str = Prop::FlashCreature;
    const FOUND: &str = Prop::Shielded;

    /// Two spells of different mana values are on the stack, and the creature spell of mana value 3
    /// is exiled. The opponent has a card of mana value 3 above one of 4.
    const fn exiles_the_creature(title: &'static str) -> Scenario {
        Scenario::new(title)
            .battlefield(
                P0,
                &[
                    POD,
                    Card::Mountain,
                    Card::Plains,
                    Card::Plains,
                    Card::Plains,
                    Card::Island,
                    Card::Island,
                ],
            )
            .hand(P0, &[CREATURE, RESPONSE])
            .library(P1, &[Card::Island, DECOY, FOUND, Card::Island])
    }

    pub const SCENARIOS: &[Scenario] = &[
        exiles_the_creature("The card one mana value above the exiled spell is cast free").actions(
            &[
                ME.casts(CREATURE),
                ME.casts(RESPONSE),
                ME.activates(POD, 0),
                ME.chooses(DecisionKind::ChooseObject, CREATURE),
                ME.has(Zone::Exile, CREATURE, 1),
                ME.life(18),
                Resolve,
                ME.chooses(DecisionKind::CastOffer, FOUND),
                Resolve,
                ME.controls(FOUND, 1),
                THEM.has(Zone::Library, DECOY, 1),
                THEM.has_cards(Zone::Library, 3),
            ],
        ),
        exiles_the_creature("A declined card stays in exile").actions(&[
            ME.casts(CREATURE),
            ME.casts(RESPONSE),
            ME.activates(POD, 0),
            ME.chooses(DecisionKind::ChooseObject, CREATURE),
            Resolve,
            ME.answers(DecisionKind::CastOffer, Pick::Pass),
            THEM.has(Zone::Exile, FOUND, 1),
            ME.controls(FOUND, 0),
        ]),
    ];
}
