// Generated from the card store by `just card header`: notes go below the end marker.
//! Sorin, Solemn Visitor {2}{W}{B}
//! Legendary Planeswalker — Sorin, loyalty 4
//!
//! +1: Until your next turn, creatures you control get +1/+0 and gain lifelink.
//! −2: Create a 2/2 black Vampire creature token with flying.
//! −6: You get an emblem with "At the beginning of each opponent's upkeep, that player sacrifices a
//! creature of their choice."
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Sorin, Solemn Visitor
static VAMPIRE: CardDef = Token::VampireToken.keywords(Keywords::FLYING).card();
pub static EMBLEM: CardDef = card(
    "Sorin, Solemn Visitor Emblem",
    &[Face::EMPTY.abilities(&[Ability::triggered(&Trigger::step(
        TurnStep::Upkeep,
        Players::EachOpponent,
    ))
    .effect(&sacrifice_chosen(
        that_player(),
        Filter::Types(Types::CREATURE),
        1,
    ))])],
);

pub static CARD: CardDef = Printed::SorinSolemnVisitor
    .abilities(&[
        Ability::activated(Cost::loyalty(1)).effect(&modify(
            permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
            ])),
            &[
                Modification::ModifyPt(1, 0),
                Modification::AddKeywords(Keywords::LIFELINK),
            ],
            Duration::UntilYourNextTurn,
        )),
        Ability::activated(Cost::loyalty(-2)).effect(&create_tokens(you(), &VAMPIRE, 1)),
        Ability::activated(Cost::loyalty(-6)).effect(&get_emblem(you(), &EMBLEM)),
    ])
    .card()
    .creating(&[&VAMPIRE, &EMBLEM]);
