// Generated from the card store by `just card header`: notes go below the end marker.
//! Katara, Seeking Revenge {3}{U/B}
//! Legendary Creature — Human Warrior Ally, 3/3
//!
//! As an additional cost to cast this spell, you may waterbend {2}. (While paying a waterbend cost,
//! you can tap your artifacts and creatures to help. Each one pays for {1}.)
//! When Katara enters, draw a card, then discard a card unless her additional cost was paid.
//! Katara gets +1/+1 for each Lesson card in your graveyard.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static LESSONS: Amount = Amount::Count(&cards_in(
    Zone::Graveyard,
    &Players::You,
    Filter::Subtype(Subtype::Lesson),
));

pub static CARD: CardDef = Printed::KataraSeekingRevenge
    .casting(&[CastingOption::Additional {
        cost: ManaCost::generic(2),
        parts: &[CostPart::waterbend(2)],
    }])
    .abilities(&[
        when_enters(&sequence(&[
            draw(you(), 1),
            if_then(
                Condition::Not(&Condition::Paid(CastingKind::Additional)),
                &discard(you(), 1),
            ),
        ])),
        Ability::static_ability(&LayerSpec {
            affected: Objects::This,
            condition: None,
            modifications: &[Modification::plus_pt_by(&LESSONS, &LESSONS)],
        }),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const KATARA: &str = Card::KataraSeekingRevenge;

    /// Player 0 casts Katara and pays the additional cost.
    const WATERBENDS: Action = Action::Cast {
        player: P0,
        card: KATARA,
        face: FaceIx::FRONT,
        costs: Castings::only(0),
    };

    const fn with_a_card_in_hand() -> Scenario {
        Scenario::setup()
            .hand(P0, &[KATARA, Card::Swamp])
            .library(P0, &[Card::Plains, Card::Plains])
    }

    pub const SCENARIOS: &[Scenario] = &[
        with_a_card_in_hand()
            .titled("Katara's waterbend cost paid by tapping discards nothing")
            .battlefield(
                P0,
                &[
                    Card::Island,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                    Prop::Vanilla,
                    Prop::Artifact,
                ],
            )
            .actions(&[
                WATERBENDS,
                ME.chooses(DecisionKind::ManaPayment, Prop::Vanilla),
                ME.tapped(Prop::Vanilla, 1),
                ME.tapped(Prop::Artifact, 1),
                ME.tapped(Card::Island, 4),
                Resolve,
                Resolve,
                ME.has_cards(Zone::Hand, 2),
                ME.has_cards(Zone::Graveyard, 0),
            ]),
        // Paid with mana alone, the additional cost is still paid (see CR 701.67c).
        with_a_card_in_hand()
            .titled("Katara's waterbend cost paid with mana alone discards nothing")
            .battlefield(P0, &[Card::Island; 6])
            .actions(&[
                WATERBENDS,
                ME.tapped(Card::Island, 6),
                Resolve,
                Resolve,
                ME.has_cards(Zone::Hand, 2),
                ME.has_cards(Zone::Graveyard, 0),
            ]),
        with_a_card_in_hand()
            .titled("Katara cast without her waterbend cost taps nothing for it and discards")
            .battlefield(
                P0,
                &[
                    Card::Island,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                    Prop::Vanilla,
                    Prop::Artifact,
                ],
            )
            .actions(&[
                ME.casts(KATARA),
                ME.tapped(Prop::Vanilla, 0),
                ME.tapped(Prop::Artifact, 0),
                Resolve,
                Resolve,
                ME.chooses(DecisionKind::ChooseObject, Card::Swamp),
                ME.has(Zone::Hand, Card::Plains, 1),
                ME.has(Zone::Graveyard, Card::Swamp, 1),
            ]),
        Scenario::new("Katara counts the Lesson cards in her controller's graveyard alone")
            .battlefield(P0, &[KATARA])
            .graveyard(
                P0,
                &[
                    Card::WaterbendersRestoration,
                    Card::WaterbendersRestoration,
                    Card::Island,
                ],
            )
            .graveyard(P1, &[Card::WaterbendersRestoration])
            .interaction(&[Card::WaterbendersRestoration])
            .actions(&[ME.pt(KATARA, 5, 5)]),
    ];
}
