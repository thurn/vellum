// Generated from the card store by `just card header`: notes go below the end marker.
//! Party Thrasher {1}{R}
//! Creature — Lizard Wizard, 1/4
//!
//! Noncreature spells you cast from exile have convoke. (Each creature you tap while casting a
//! noncreature spell from exile pays for {1} or one mana of that creature's color.)
//! At the beginning of your first main phase, you may discard a card. If you do, exile the top two
//! cards of your library, then choose one of them. You may play that card this turn.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "Noncreature spells you cast from exile have convoke."
static CONVOKE: RuleChange = RuleChange {
    players: Players::You,
    what: Governed::GrantPayment {
        spells: Filter::All(&[Filter::Not(&creature()), Filter::InZone(Zone::Exile)]),
        keyword: Keywords::CONVOKE,
    },
    when: When::AsUsual,
};

/// "Exile the top two cards of your library, then choose one of them. You may play that card
/// this turn."
const EXILE_TWO: Effect = sequence(&[
    exile(top_of_library(&you(), 2)),
    choose(you(), those(), Prompt::new(Purpose::Choose).most(1)),
    permit_cast(
        you(),
        those(),
        Duration::EndOfTurn,
        CastTerms::PLAIN.played().worded_this_turn(),
    ),
]);

pub static CARD: CardDef = Printed::PartyThrasher
    .abilities(&[
        Ability::rule_change(&CONVOKE),
        Ability::triggered(&Trigger::step(TurnStep::PrecombatMain, Players::You)).effect(
            &sequence(&[
                may(you(), &discard(you(), 1)),
                if_then(Condition::Did, &EXILE_TWO),
            ]),
        ),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("Party Thrasher gives convoke to Memnarch cast from exile")
                .interaction(&[Card::Memnarch, Card::AccordersShield, Card::Memnite])
                .seed(0)
                .at(1, P0, TurnStep::PrecombatMain)
                .battlefield(P0, &[Card::PartyThrasher])
                .hand(P0, &[Card::Memnarch])
                .library(
                    P0,
                    &[
                        Card::AccordersShield,
                        Card::Memnite,
                        Card::Island,
                        Card::Island,
                        Card::Island,
                        Card::Island,
                        Card::Island,
                    ],
                )
                .library(P1, &[Card::Island; 20])
                .actions(&[
                    Action::answer(P0, DecisionKind::YesNo, Pick::Yes),
                    Action::choose(P0, DecisionKind::ChooseObject, Card::Memnite),
                    Action::pass(P0),
                    Action::answer(P0, DecisionKind::Attacker, Pick::Done),
                    Action::cast(P0, Card::Memnite),
                    Action::AdvanceTo {
                        turn: 1,
                        step: TurnStep::End,
                    },
                    Action::assert(Assertion::Count {
                        player: P0,
                        zone: Zone::Graveyard,
                        card: Some(Card::Memnarch),
                        count: 1,
                    }),
                    Action::assert(Assertion::Controls {
                        player: P0,
                        card: Card::Memnite,
                        count: 1,
                    }),
                    Action::assert(Assertion::Count {
                        player: P0,
                        zone: Zone::Exile,
                        card: Some(Card::AccordersShield),
                        count: 1,
                    }),
                ]),
        ];
}
