// Generated from the card store by `just card header`: notes go below the end marker.
//! Robber of the Rich {1}{R}
//! Creature — Human Archer Rogue, 2/2
//!
//! Reach, haste
//! Whenever this creature attacks, if defending player has more cards in hand than you, exile the
//! top card of their library. During any turn you attacked with a Rogue, you may cast that card and
//! you may spend mana as though it were mana of any color to cast that spell.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const ROGUE: Filter = Filter::Subtype(Subtype::Rogue);

pub static CARD: CardDef = Printed::RobberOfTheRich
    .keywords(Keywords::HASTE.union(Keywords::REACH))
    .abilities(&[Ability::triggered(&Trigger::ATTACKS)
        .only_if(&Condition::Compare(
            Amount::Count(&hand_of(&Players::DefendingPlayer)),
            Comparison::MoreThan,
            Amount::Count(&hand_of(&Players::You)),
        ))
        .effect(&sequence(&[
            exile(top_of_library(&Players::DefendingPlayer, 1)),
            permit_cast(
                you(),
                those(),
                Duration::Indefinite,
                CastTerms::PLAIN
                    .any_color()
                    .only_if(&Condition::AttackedWith(Players::You, &ROGUE)),
            ),
        ]))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[
Scenario::new("Robber of the Rich lets you cast Whitesun's Passage from an opponent's library after attacking")
.interaction(&[Card::WhitesunsPassage])
    .seed(0)
    .at(1, P0, TurnStep::PrecombatMain)
    .battlefield(P0, &[Card::Mountain, Card::Mountain, Card::RobberOfTheRich])
    .hand(P1, &[Card::Mountain, Card::Mountain, Card::Mountain])
    .library(P1, &[Card::WhitesunsPassage])
    .actions(&[
        Action::choose(P0, DecisionKind::Attacker, Card::RobberOfTheRich),
        Action::pass(P0),
        Action::pass(P0),
        Action::pass(P0),
        Action::pass(P0),
        Action::cast(P0, Card::WhitesunsPassage),
        Action::AdvanceTo { turn: 1, step: TurnStep::End },
        Action::assert(Assertion::Life { player: P0, life: 25 }),
        Action::assert(Assertion::Count { player: P1, zone: Zone::Graveyard, card: Some(Card::WhitesunsPassage), count: 1 }),
    ]),
    ];
}
