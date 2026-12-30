// Generated from the card store by `just card header`: notes go below the end marker.
//! Grave Endeavor {5}{B}{B}
//! Instant
//!
//! Roll two d10 and choose one result. Return a creature card from your graveyard to the
//! battlefield with a number of +1/+1 counters on it equal to that result. Then each opponent loses
//! X life and you gain X life, where X is the other result.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
static RETURN_THEN_DRAIN: Effect = Effect::assign_pair(
    &with_saved_count(
        &Amount::ThatMany,
        &sequence(&[
            choose(
                you(),
                cards_in(Zone::Graveyard, &Players::You, creature()),
                Prompt::new(Purpose::Choose)
                    .most(1)
                    .places(Place::Battlefield, Place::None),
            ),
            put_onto_battlefield(&PutOnto {
                counters: &[(CounterKind::PlusOne, Amount::Carried)],
                ..onto_battlefield(those())
            }),
        ]),
    ),
    &with_saved_count(
        &Amount::ThatMany,
        &sequence(&[
            Effect::LoseLife {
                player: each_opponent(),
                amount: Amount::Carried,
            },
            Effect::GainLife {
                player: you(),
                amount: Amount::Carried,
            },
        ]),
    ),
);

pub static CARD: CardDef = Printed::GraveEndeavor
    .abilities(&[
        Ability::spell().effect(&Effect::Choice(ChoiceEffect::RollGroup(GroupRoll {
            players: you(),
            count: Amount::Fixed(2),
            sides: 10,
            bonus: Amount::Fixed(0),
            highest_only: false,
            then: &[RETURN_THEN_DRAIN],
        }))),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const SETUP: Scenario = Scenario::setup()
        .hand(P0, &[Card::GraveEndeavor])
        .battlefield(P0, &[Card::Swamp; 7]);

    const CAST: Action = ME.casts(Card::GraveEndeavor);

    pub const SCENARIOS: &[Scenario] = &[
        SETUP
            .titled("the chosen result is counters and the other one a drain of each opponent")
            .seats(3)
            .rolls(&[3, 7])
            .graveyard(P0, &[Prop::GreenCreature, Prop::GreenWhiteCreature])
            .actions(&[
                CAST,
                Resolve,
                ME.answers(DecisionKind::Mode, Pick::Number { n: 3 }),
                ME.picks(Prop::GreenWhiteCreature),
                ME.counters(Prop::GreenWhiteCreature, CounterKind::PlusOne, 3),
                ME.has(Zone::Graveyard, Prop::GreenCreature, 1),
                Player(P1).life(13),
                Player(P2).life(13),
                ME.life(27),
            ]),
        SETUP
            .titled("with no creature card in the graveyard the drain still happens")
            .rolls(&[2, 5])
            .actions(&[
                CAST,
                Resolve,
                ME.answers(DecisionKind::Mode, Pick::Number { n: 5 }),
                THEM.life(18),
                ME.life(22),
            ]),
    ];
}
