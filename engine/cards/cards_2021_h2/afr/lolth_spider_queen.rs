// Generated from the card store by `just card header`: notes go below the end marker.
//! Lolth, Spider Queen {3}{B}{B}
//! Legendary Planeswalker — Lolth, loyalty 4
//!
//! Whenever a creature you control dies, put a loyalty counter on Lolth.
//! 0: You draw a card and you lose 1 life.
//! −3: Create two 2/1 black Spider creature tokens with reach and menace.
//! −8: You get an emblem with "Whenever an opponent is dealt combat damage by one or more creatures
//! you control, if that player lost less than 8 life this turn, they lose life equal to the
//! difference."
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

// Token printings as made by: Lolth, Spider Queen
static SPIDER: CardDef = Token::SpiderTokenB
    .keywords(Keywords::REACH.union(Keywords::MENACE))
    .card();

const TRIGGER_1: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Dies,
    vellum_card::Subject::A(Filter::All(&[
        Filter::Types(Types::CREATURE),
        Filter::Whose(&Players::You),
    ])),
);

const LOST_THIS_TURN: Amount = Amount::Tally(Players::ThatPlayer, Tally::LifeLost, Span::ThisTurn);

static EMBLEM: CardDef = card(
    "Lolth, Spider Queen Emblem",
    &[
        Face::EMPTY.abilities(&[Ability::triggered(&Trigger::combat_damage_batch(
            Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
            Players::EachOpponent,
        ))
        .only_if(&Condition::Compare(
            LOST_THIS_TURN,
            Comparison::LessThan,
            Amount::Fixed(8),
        ))
        .effect(&Effect::LoseLife {
            player: that_player(),
            amount: Amount::Difference(&Amount::Fixed(8), &LOST_THIS_TURN),
        })]),
    ],
);

pub static CARD: CardDef = Printed::LolthSpiderQueen
    .abilities(&[
        Ability::triggered(&TRIGGER_1).effect(&add_counters(this(), CounterKind::Loyalty, 1)),
        Ability::activated(Cost::loyalty(0))
            .effect(&sequence(&[draw(you(), 1), lose_life(you(), 1)])),
        Ability::activated(Cost::loyalty(-3)).effect(&create_tokens(you(), &SPIDER, 2)),
        Ability::activated(Cost::loyalty(-8)).effect(&get_emblem(you(), &EMBLEM)),
    ])
    .wordings(&[Wording::of(1).says_you().joined(&[Join::And])])
    .card()
    .creating(&[&SPIDER, &EMBLEM]);
