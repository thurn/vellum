// Generated from the card store by `just card header`: notes go below the end marker.
//! Retreat to Emeria {3}{W}
//! Enchantment
//!
//! Landfall — Whenever a land you control enters, choose one —
//! • Create a 1/1 white Kor Ally creature token.
//! • Creatures you control get +1/+1 until end of turn.
// End of the generated card header.
// Provisional (unread d1a71bed5144, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Retreat to Emeria
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Enters,
    vellum_card::Subject::A(Filter::All(&[
        Filter::Types(Types::LAND),
        Filter::Whose(&Players::You),
    ])),
);
static KOR_ALLY: CardDef = Token::KorAllyToken.card();

pub static CARD: CardDef = Printed::RetreatToEmeria
    .abilities(&[Ability::triggered(&TRIGGER_0)
        .choosing(&Modal::choose_one(&[
            Mode::new(&create_tokens(you(), &KOR_ALLY, 1), &[]),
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
        ]))
        .landfall()])
    .card()
    .creating(&[&KOR_ALLY]);
