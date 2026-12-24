// Generated from the card store by `just card header`: notes go below the end marker.
//! June, Bounty Hunter {1}{B}
//! Legendary Creature — Human Mercenary, 2/2
//!
//! June can't be blocked as long as you've drawn two or more cards this turn.
//! {1}, Sacrifice another creature: Create a Clue token. Activate only during your turn. (It's an
//! artifact with "{2}, Sacrifice this token: Draw a card.")
// End of the generated card header.
// Provisional (proof, oracle-gap, rulings, sampled): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::CLUE;

const DREW_TWO: Condition = Condition::Compare(
    Amount::Tally(Players::You, Tally::CardsDrawn, Span::ThisTurn),
    Comparison::AtLeast,
    Amount::Fixed(2),
);

pub static CARD: CardDef = Printed::JuneBountyHunter
    .abilities(&[
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::BeBlocked(Objects::This),
            when: When::AsUsual,
        })
        .only_if(&DREW_TWO),
        Ability::activated(Cost::of(
            mana("{1}"),
            &[CostPart::sacrifice_another(Filter::Types(Types::CREATURE))],
        ))
        .during_your_turn()
        .effect(&create_tokens(you(), &CLUE, 1)),
    ])
    .card()
    .creating(&[&CLUE]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("June stays blockable beside Secret Tunnel, whose rule has no condition")
                .interaction(&[Card::SecretTunnel])
                .battlefield(P0, &[Card::JuneBountyHunter, Card::SecretTunnel])
                .battlefield(P1, &[Card::WallOfStone])
                .actions(&[
                    ME.attacks_with(Card::JuneBountyHunter),
                    THEM.deciding(DecisionKind::Blocker, 2),
                ]),
        ];
}
