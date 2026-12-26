// Generated from the card store by `just card header`: notes go below the end marker.
//! Tilonalli's Summoner {1}{R}
//! Creature — Human Shaman, 1/1
//!
//! Ascend (If you control ten or more permanents, you get the city's blessing for the rest of the
//! game.)
//! Whenever this creature attacks, you may pay {X}{R}. If you do, create X 1/1 red Elemental
//! creature tokens that are tapped and attacking. At the beginning of the next end step, exile
//! those tokens unless you have the city's blessing.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
static ELEMENTAL: CardDef = Token::ElementalTokenR11.card();

pub static CARD: CardDef = Printed::TilonallisSummoner
    .keywords(Keywords::ASCEND)
    .abilities(&[
        Ability::triggered(&Trigger::ATTACKS).effect(&sequence(&[
            may_pay(you(), mana("{X}{R}")),
            if_then(
                if_you_do(),
                &sequence(&[
                    create_tokens_arriving(
                        you(),
                        &ELEMENTAL,
                        Amount::X,
                        Arrival::attacking(Players::EachOpponent),
                    ),
                    delay_with(1, those()),
                ]),
            ),
        ])),
        Ability::triggered(&Trigger::step(TurnStep::End, Players::EachPlayer).next()).effect(
            &if_then(
                Condition::Not(&Condition::Holds(
                    you(),
                    vellum_card::PlayerDesignation::CitysBlessing,
                )),
                &exile(Objects::Carried),
            ),
        ),
    ])
    .card()
    .creating(&[&ELEMENTAL]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const SUMMONER: &str = Card::TilonallisSummoner;

    pub const SCENARIOS: &[Scenario] = &[Scenario::new(
        "Without the blessing only the Elemental tokens are exiled at the end step",
    )
    .at(1, P0, TurnStep::BeginningOfCombat)
    .battlefield(
        P0,
        &[SUMMONER, Card::Mountain, Card::Mountain, Card::Mountain],
    )
    .actions(&[
        ME.attacks_with(SUMMONER),
        Resolve,
        ME.yes(),
        ME.x(2),
        ME.controls("Elemental Token", 2),
        advance_to(1, TurnStep::End),
        Resolve,
        ME.controls("Elemental Token", 0),
        ME.controls(SUMMONER, 1),
    ])];
}
