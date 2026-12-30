// Generated from the card store by `just card header`: notes go below the end marker.
//! Lightning Phoenix {2}{R}
//! Creature — Phoenix, 2/2
//!
//! Flying, haste
//! This creature can't block.
//! At the beginning of your end step, if an opponent was dealt 3 or more damage this turn, you may
//! pay {R}. If you do, return this card from your graveyard to the battlefield.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const OPPONENT_DEALT_THREE: Condition = Condition::Compare(
    Amount::Most(
        Players::EachOpponent,
        &Amount::Tally(Players::You, Tally::DamageTaken, Span::ThisTurn),
    ),
    Comparison::AtLeast,
    Amount::Fixed(3),
);

pub static CARD: CardDef = Printed::LightningPhoenix
    .keywords(Keywords::FLYING.union(Keywords::HASTE))
    .abilities(&[
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::Block(Objects::This),
            when: When::Never,
        }),
        Ability::triggered(&Trigger::step(TurnStep::End, Players::You))
            .in_graveyard()
            .only_if(&OPPONENT_DEALT_THREE)
            .effect(&sequence(&[
                may_pay(you(), mana("{R}")),
                if_then(if_you_do(), &return_to_battlefield(this())),
            ])),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const PHOENIX: &str = Card::LightningPhoenix;

    pub const SCENARIOS: &[Scenario] = &[
        // Ruling: the damage counts though the opponent it was dealt to has lost the game.
        Scenario::new("Lightning Phoenix counts the damage dealt to an opponent who lost")
            .seats(3)
            .life(P1, 3)
            .graveyard(P0, &[PHOENIX])
            .battlefield(P0, &[Card::Mountain, Prop::GreenWhiteCreature])
            .actions(&[
                ME.attacks_with(Prop::GreenWhiteCreature),
                ME.answers(DecisionKind::AttackTarget, Pick::Player { player: P1 }),
                advance_to(1, TurnStep::End),
                Resolve,
                ME.yes(),
                ME.has(Zone::Battlefield, PHOENIX, 1),
            ]),
    ];
}
