// Generated from the card store by `just card header`: notes go below the end marker.
//! Black Panther, Vanguard {2}{G}{W}
//! Legendary Creature — Human Warrior Hero, 4/4
//!
//! Whenever another nontoken Hero you control enters, choose one —
//! • Create a 1/1 white Soldier creature token.
//! • Creatures you control get +1/+1 until end of turn.
// End of the generated card header.
// Provisional (unread 71cbc0a1495a, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Black Panther, Vanguard
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Enters,
    vellum_card::Subject::Another(Filter::All(&[
        Filter::Subtype(Subtype::Hero),
        Filter::Not(&Filter::Token),
        Filter::Whose(&Players::You),
    ])),
);
static SOLDIER: CardDef = Token::SoldierToken.card();

pub static CARD: CardDef = Printed::BlackPantherVanguard
    .abilities(&[
        Ability::triggered(&TRIGGER_0).choosing(&Modal::choose_one(&[
            Mode::new(&create_tokens(you(), &SOLDIER, 1), &[]),
            Mode::new(
                &modify(
                    permanents(Filter::All(&[
                        Filter::Types(Types::CREATURE),
                        Filter::Whose(&Players::You),
                    ])),
                    &[Modification::ModifyPt(1, 1)],
                    Duration::EndOfTurn,
                ),
                &[],
            ),
        ])),
    ])
    .card()
    .creating(&[&SOLDIER]);
