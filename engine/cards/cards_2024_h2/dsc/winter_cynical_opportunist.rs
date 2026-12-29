// Generated from the card store by `just card header`: notes go below the end marker.
//! Winter, Cynical Opportunist {2}{B}{G}
//! Legendary Creature — Human Warlock, 2/5
//!
//! Deathtouch
//! Whenever Winter attacks, mill three cards.
//! Delirium — At the beginning of your end step, you may exile any number of cards from your
//! graveyard with four or more card types among them. If you do, put a permanent card from among
//! them onto the battlefield with a finality counter on it.
// End of the generated card header.
// Provisional (proof, oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const FOUR_TYPES: Cost = Cost::of(
    ManaCost::NONE,
    &[CostPart::Chosen(
        CostAction::Exile,
        Chosen {
            zone: Zone::Graveyard,
            filter: Filter::Any,
            other: false,
            measure: Measure::CardTypes(4),
        },
    )],
);

pub static CARD: CardDef = Printed::WinterCynicalOpportunist
    .keywords(Keywords::DEATHTOUCH)
    .abilities(&[
        whenever_attacks(&mill(you(), 3)),
        Ability::triggered(&Trigger::step(TurnStep::End, Players::You)).effect(&sequence(&[
            Effect::MayPay {
                player: you(),
                cost: FOUR_TYPES,
            },
            if_then(
                Condition::Did,
                &sequence(&[
                    choose(
                        you(),
                        matching(&those(), Filter::Types(Types::PERMANENT)),
                        Prompt::new(Purpose::Choose).most(1),
                    ),
                    put_onto_battlefield(&PutOnto {
                        counters: &[(CounterKind::Finality, Amount::Fixed(1))],
                        ..onto_battlefield(those())
                    }),
                ]),
            ),
        ])),
    ])
    .flavor_words(&[FlavorWord::new(1, "Delirium")])
    .card();
