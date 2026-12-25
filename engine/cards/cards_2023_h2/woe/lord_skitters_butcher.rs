// Generated from the card store by `just card header`: notes go below the end marker.
//! Lord Skitter's Butcher {2}{B}
//! Creature — Rat Peasant, 2/3
//!
//! When this creature enters, choose one —
//! • Create a 1/1 black Rat creature token with "This token can't block."
//! • You may sacrifice another creature. If you do, scry 2, then draw a card.
//! • Creatures you control gain menace until end of turn.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Lord Skitter's Butcher
static RAT: CardDef = Token::RatToken
    .abilities(&[Ability::rule_change(&RuleChange {
        players: Players::You,
        what: Governed::Block(Objects::This),
        when: When::Never,
    })])
    .card();

static MODES: Modal = Modal::choose_one(&[
    Mode::new(&create_tokens(you(), &RAT, 1), &[]),
    Mode::new(
        &sequence(&[
            may(you(), &sacrifice_another(you(), creature())),
            if_then(if_you_do(), &sequence(&[scry(you(), 2), draw(you(), 1)])),
        ]),
        &[],
    ),
    Mode::new(
        &modify(
            permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
            ])),
            &[Modification::AddKeywords(Keywords::MENACE)],
            Duration::EndOfTurn,
        ),
        &[],
    ),
]);

pub static CARD: CardDef = Printed::LordSkittersButcher
    .abilities(&[Ability::triggered(&Trigger::ENTERS).choosing(&MODES)])
    .card()
    .creating(&[&RAT]);
