// Generated from the card store by `just card header`: notes go below the end marker.
//! Kitt Kanto, Mayhem Diva {1}{R}{G}{W}
//! Legendary Creature — Cat Bard Druid, 3/3
//!
//! When Kitt Kanto enters, create a 1/1 green and white Citizen creature token.
//! At the beginning of combat on each player's turn, you may tap two untapped creatures you
//! control. When you do, target creature that player controls gets +2/+2 and gains trample until
//! end of turn. Goad that creature.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

// Token printings as made by: Kitt Kanto, Mayhem Diva
static CITIZEN: CardDef = Token::CitizenToken.card();

const TWO_OF_YOUR_CREATURES: &[CostPart] = &[CostPart::tap_n(
    Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
    2,
)];

pub static CARD: CardDef = Printed::KittKantoMayhemDiva
    .abilities(&[
        when_enters(&create_tokens(you(), &CITIZEN, 1)),
        Ability::triggered(&Trigger::step(
            TurnStep::BeginningOfCombat,
            Players::EachPlayer,
        ))
        .effect(&sequence(&[
            may_pay_cost(you(), Cost::of(ManaCost::NONE, TWO_OF_YOUR_CREATURES)),
            reflexive(Condition::Did, 2),
        ])),
        Ability::triggered(&Trigger::REFLEXIVE)
            .target(&TargetSpec::permanent(Filter::Types(Types::CREATURE)).that_player_controls())
            .effect(&sequence(&[
                modify(
                    target(),
                    &[
                        Modification::ModifyPt(2, 2),
                        Modification::AddKeywords(Keywords::TRAMPLE),
                    ],
                    Duration::EndOfTurn,
                ),
                goad(target()),
            ])),
    ])
    .wordings(&[Wording::of(2).refers(&[(0, Reference::That(ReferenceNoun::Creature))])])
    .card()
    .creating(&[&CITIZEN]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[Scenario::new(
        "On an opponent's turn, tapping two creatures pumps and goads that player's creature",
    )
    .battlefield(
        P0,
        &[
            Card::KittKantoMayhemDiva,
            Card::GrizzlyBears,
            Card::EliteVanguard,
        ],
    )
    .battlefield(P1, &[Card::HillGiant])
    .at(1, P1, TurnStep::PrecombatMain)
    .actions(&[
        advance_to(1, TurnStep::BeginningOfCombat),
        Resolve,
        ME.picks_up_to(Card::GrizzlyBears),
        ME.picks_up_to(Card::EliteVanguard),
        Resolve,
        THEM.pt(Card::HillGiant, 5, 5),
        ME.tapped(Card::GrizzlyBears, 1),
    ])];
}
