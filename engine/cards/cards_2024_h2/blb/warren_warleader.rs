// Generated from the card store by `just card header`: notes go below the end marker.
//! Warren Warleader {2}{W}{W}
//! Creature — Rabbit Knight, 4/4
//!
//! Offspring {2} (You may pay an additional {2} as you cast this spell. If you do, when this
//! creature enters, create a 1/1 token copy of it.)
//! Whenever you attack, choose one —
//! • Create a 1/1 white Rabbit creature token that's tapped and attacking.
//! • Attacking creatures you control get +1/+1 until end of turn.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static RABBIT: CardDef = Token::RabbitToken.card();

static MODAL: Modal = Modal::choose_one(&[
    Mode::new(
        &create_attacking_tokens(Players::You, &RABBIT, 1, Players::EachOpponent),
        &[],
    ),
    Mode::new(
        &modify(
            permanents(Filter::All(&[creature(), yours(), Filter::Attacking])),
            &[Modification::ModifyPt(1, 1)],
            Duration::EndOfTurn,
        ),
        &[],
    ),
]);

pub static CARD: CardDef = Printed::WarrenWarleader
    .abilities(&[
        Ability::offspring(),
        Ability::triggered(&Trigger::attack(Players::You)).choosing(&MODAL),
    ])
    .casting(&[CastingOption::Offspring(mana("{2}"))])
    .excepts(&[CopyException::ONE_ONE])
    .card()
    .creating(&[&RABBIT]);
