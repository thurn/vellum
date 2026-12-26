// Generated from the card store by `just card header`: notes go below the end marker.
//! Kaito Shizuki {1}{U}{B}
//! Legendary Planeswalker — Kaito, loyalty 3
//!
//! At the beginning of your end step, if Kaito entered this turn, he phases out.
//! +1: Draw a card. Then discard a card unless you attacked this turn.
//! −2: Create a 1/1 blue Ninja creature token with "This token can't be blocked."
//! −7: You get an emblem with "Whenever a creature you control deals combat damage to a player,
//! search your library for a blue or black creature card, put it onto the battlefield, then
//! shuffle."
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::{Dealing, DealtTo, Subject};

// Token printings as made by: Kaito Shizuki
static NINJA: CardDef = Token::NinjaToken
    .abilities(&[Ability::rule_change(&RuleChange {
        players: Players::You,
        what: Governed::BeBlocked(Objects::This),
        when: When::AsUsual,
    })])
    .card();

pub static EMBLEM: CardDef = card(
    "Kaito Shizuki Emblem",
    &[
        Face::EMPTY.abilities(&[Ability::triggered(&Trigger::deals_damage(
            Subject::A(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
            ])),
            Dealing::Combat,
            DealtTo::Player,
        ))
        .effect(&search(
            you(),
            Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::AnyOf(&[Filter::Colors(Colors::BLUE), Filter::Colors(Colors::BLACK)]),
            ]),
            Found::OntoBattlefield,
        ))]),
    ],
);

pub static CARD: CardDef = Printed::KaitoShizuki
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::End, Players::You))
            .only_if(&Condition::EnteredThisTurn(this()))
            .effect(&phase_out(this())),
        Ability::activated(Cost::loyalty(1)).effect(&sequence(&[
            draw(you(), 1),
            if_then(
                Condition::Not(&Condition::AttackedThisTurn(you())),
                &discard(you(), 1),
            ),
        ])),
        Ability::activated(Cost::loyalty(-2)).effect(&create_tokens(you(), &NINJA, 1)),
        Ability::activated(Cost::loyalty(-7)).effect(&get_emblem(you(), &EMBLEM)),
    ])
    .wordings(&[
        Wording::of(1).joined(&[Join::StopThen]),
        Wording::of(3).refers(&[(0, Reference::It)]),
    ])
    .card()
    .creating(&[&NINJA, &EMBLEM]);
