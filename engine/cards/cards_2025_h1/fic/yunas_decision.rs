// Generated from the card store by `just card header`: notes go below the end marker.
//! Yuna's Decision {3}{G}
//! Sorcery
//!
//! Choose one —
//! • Continue the Pilgrimage — Sacrifice a creature. If you do, draw a card, then you may put a
//! creature card and/or a land card from your hand onto the battlefield.
//! • Find Another Way — Return one or two target permanent cards from your graveyard to your hand.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static MODES: Modal = Modal::choose_one(&[
    Mode::new(
        &sequence(&[
            sacrifice_chosen(you(), creature(), 1),
            if_then(
                Condition::Did,
                &sequence(&[
                    draw(you(), 1),
                    choose_one_of_each(
                        you(),
                        Objects::Matching(
                            &cards_in(Zone::Hand, &Players::You, Filter::Any),
                            Filter::AnyOf(&[
                                Filter::Types(Types::CREATURE),
                                Filter::Types(Types::LAND),
                            ]),
                        ),
                        Prompt::new(Purpose::Choose).places(Place::Battlefield, Place::None),
                    ),
                    put_onto_battlefield(&onto_battlefield_under(those(), you())),
                ]),
            ),
        ]),
        &[],
    )
    .costed(ManaCost::NONE, Some("Continue the Pilgrimage")),
    Mode::new(
        &return_to_hand(target()),
        &[TargetSpec::exactly(
            2,
            TargetKind::GraveyardCard,
            Filter::All(&[
                Filter::Types(Types::PERMANENT),
                Filter::Whose(&Players::You),
            ]),
        )
        .range(1, 2)],
    )
    .costed(ManaCost::NONE, Some("Find Another Way")),
]);

pub static CARD: CardDef = Printed::YunasDecision
    .abilities(&[Ability::modal(&MODES)])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const DECISION: &str = Card::YunasDecision;

    pub const SCENARIOS: &[Scenario] = &[
        // Mode 1: sacrifice a creature, draw a card, put both a creature and a land from hand onto battlefield.
        Scenario::new("mode 1 sacrifices, draws, and puts a creature and land onto the battlefield")
            .hand(P0, &[DECISION, Card::GrizzlyBears, Card::Forest])
            .battlefield(
                P0,
                &[
                    Prop::Vanilla,
                    Card::Forest,
                    Card::Forest,
                    Card::Forest,
                    Card::Forest,
                ],
            )
            .library(P0, &[Card::Plains])
            .actions(&[
                ME.casts(DECISION),
                Resolve,
                ME.picks_up_to(Card::GrizzlyBears),
                ME.picks_up_to(Card::Forest),
                ME.controls(Prop::Vanilla, 0),
                ME.controls(Card::GrizzlyBears, 1),
                ME.controls(Card::Forest, 5),
            ]),
        // Mode 2: return two permanent cards from graveyard to hand.
        Scenario::new("mode 2 returns two permanent cards from graveyard to hand")
            .hand(P0, &[DECISION])
            .graveyard(P0, &[Card::GrizzlyBears, Card::Forest, Card::Plains])
            .battlefield(
                P0,
                &[Card::Forest, Card::Forest, Card::Forest, Card::Forest],
            )
            .actions(&[
                ME.casts(DECISION),
                ME.answers(DecisionKind::Mode, Pick::Number { n: 1 }),
                ME.answers(DecisionKind::TargetCount, Pick::Number { n: 2 }),
                ME.targets(Card::GrizzlyBears),
                ME.targets(Card::Forest),
                Resolve,
                ME.has_cards(Zone::Hand, 2),
            ]),
    ];
}
