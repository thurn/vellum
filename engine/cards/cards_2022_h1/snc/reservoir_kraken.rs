// Generated from the card store by `just card header`: notes go below the end marker.
//! Reservoir Kraken {2}{U}{U}
//! Creature — Kraken, 6/6
//!
//! Trample, ward {2}
//! At the beginning of each combat, if this creature is untapped, any opponent may tap an untapped
//! creature they control. If they do, tap this creature and create a 1/1 blue Fish creature token
//! with "This token can't be blocked."
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::cost::{Chosen, Measure};

static FISH: CardDef = Token::FishToken
    .abilities(&[Ability::rule_change(&RuleChange {
        players: Players::You,
        what: Governed::BeBlocked(Objects::This),
        when: When::AsUsual,
    })])
    .card();

pub static CARD: CardDef = Printed::ReservoirKraken
    .keywords(Keywords::TRAMPLE)
    .abilities(&[
        Ability::ward(Cost::mana(mana("{2}"))),
        Ability::triggered(&Trigger::step(
            TurnStep::BeginningOfCombat,
            Players::EachPlayer,
        ))
        .only_if(&Condition::Is(this(), Filter::Not(&Filter::Tapped)))
        .effect(&sequence(&[
            for_each_player(
                Players::EachOpponent,
                &may_pay_cost(
                    that_player(),
                    Cost::of_parts(&[CostPart::Chosen(
                        CostAction::Tap,
                        Chosen {
                            zone: Zone::Battlefield,
                            filter: Filter::Types(Types::CREATURE),
                            other: false,
                            measure: Measure::Count(1),
                        },
                    )]),
                ),
            ),
            if_then(
                Condition::Did,
                &sequence(&[Effect::Tap(this()), create_tokens(you(), &FISH, 1)]),
            ),
        ])),
    ])
    .wordings(&[Wording::of(1).joined(&[Join::Stop, Join::And]).refers(&[
        (1, Reference::It),
        (2, Reference::It),
        (3, Reference::Name),
    ])])
    .card()
    .creating(&[&FISH]);
