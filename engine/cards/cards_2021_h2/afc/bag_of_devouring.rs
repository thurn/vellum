// Generated from the card store by `just card header`: notes go below the end marker.
//! Bag of Devouring {B}
//! Artifact
//!
//! Whenever you sacrifice another nontoken artifact or creature, exile it.
//! {2}, {T}, Sacrifice another artifact or creature: Draw a card.
//! {3}, {T}, Sacrifice this artifact: Roll a d10. Return up to X cards from among cards exiled with
//! this artifact to their owners' hands, where X is the result.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const NONTOKEN_ARTIFACT_OR_CREATURE: Filter = Filter::All(&[
    Filter::AnyOf(&[
        Filter::Types(Types::ARTIFACT),
        Filter::Types(Types::CREATURE),
    ]),
    Filter::Not(&Filter::Token),
]);

const DEVOURS: Trigger = Trigger::sacrifices(
    Players::You,
    vellum_card::Subject::Another(NONTOKEN_ARTIFACT_OR_CREATURE),
);

/// "Return up to X cards from among cards exiled with this artifact to their owners' hands".
static DISGORGE: Effect = sequence(&[
    Effect::roll_d(10, &[]),
    Effect::ChooseCards {
        player: Players::You,
        among: exiled_with_this(),
        count: Amount::ThatMany,
        limit: PickLimit::UpTo,
        prompt: Prompt::new(Purpose::Choose),
    },
    return_to_hand(those()),
]);

pub static CARD: CardDef = Printed::BagOfDevouring
    .abilities(&[
        Ability::triggered(&DEVOURS).effect(&exile_linked(that_card_from_your_graveyard())),
        Ability::activated(Cost::of(
            mana("{2}"),
            &[
                CostPart::TAP,
                CostPart::sacrifice_another(Filter::AnyOf(&[
                    Filter::Types(Types::ARTIFACT),
                    Filter::Types(Types::CREATURE),
                ])),
            ],
        ))
        .effect(&draw(you(), 1)),
        Ability::activated(Cost::of(mana("{3}"), &[CostPart::TAP, CostPart::SACRIFICE]))
            .effect(&DISGORGE),
    ])
    .wordings(&[Wording::of(0).refers(&[(0, Reference::It)])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const BAG: &str = Card::BagOfDevouring;
    const COURSER: &str = Card::CentaurCourser;
    const DEEP: &[&str] = &[Card::Island, Card::Swamp, Card::Forest, Card::Plains];

    pub const SCENARIOS: &[Scenario] = &[
        // The creature goes to its owner's graveyard, is exiled from there and returns to
        // its owner's hand.
        Scenario::new("Bag of Devouring gives a borrowed creature back to its owner's hand")
            .interaction(&[Card::ControlMagic])
            .battlefield(
                P0,
                &[
                    BAG,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                    Card::Swamp,
                    Card::Swamp,
                    Card::Swamp,
                    Card::Swamp,
                    Card::Swamp,
                ],
            )
            .hand(P0, &[Card::ControlMagic])
            .battlefield(P1, &[COURSER])
            .library(P0, DEEP)
            .library(P1, DEEP)
            .rolls(&[1])
            .actions(&[
                ME.casts(Card::ControlMagic),
                Resolve,
                ME.activates(BAG, 1),
                Resolve,
                Resolve,
                THEM.has(Zone::Exile, COURSER, 1),
                advance_to(3, TurnStep::PrecombatMain),
                ME.activates(BAG, 2),
                Resolve,
                ME.picks_up_to(COURSER),
                THEM.has(Zone::Hand, COURSER, 1),
            ]),
    ];
}
