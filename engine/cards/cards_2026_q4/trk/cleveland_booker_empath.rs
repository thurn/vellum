// Generated from the card store by `just card header`: notes go below the end marker.
//! Cleveland Booker, Empath {2}{R/G}{R/G}
//! Legendary Creature — Kwejian Rogue, 2/2
//!
//! Landfall — Whenever a land you control enters, create a 2/2 red and green Worm creature token
//! with "This token can't block."
//! {8}: Creatures you control get +2/+0 until end of turn.
// End of the generated card header.
// Provisional (unread 907eb251cc41, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Cleveland Booker, Empath
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Enters,
    vellum_card::Subject::A(Filter::All(&[
        Filter::Types(Types::LAND),
        Filter::Whose(&Players::You),
    ])),
);
static WORM: CardDef = Token::WormToken
    .abilities(&[Ability::rule_change(&RuleChange {
        players: Players::You,
        what: Governed::Block(Objects::This),
        when: When::Never,
    })])
    .card();

pub static CARD: CardDef = Printed::ClevelandBookerEmpath
    .abilities(&[
        Ability::triggered(&TRIGGER_0)
            .landfall()
            .effect(&create_tokens(you(), &WORM, 1)),
        Ability::activated(Cost::mana(mana("{8}"))).effect(&modify(
            permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
            ])),
            &[Modification::ModifyPt(2, 0)],
            Duration::EndOfTurn,
        )),
    ])
    .card()
    .creating(&[&WORM]);
