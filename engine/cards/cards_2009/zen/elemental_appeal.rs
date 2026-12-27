// Generated from the card store by `just card header`: notes go below the end marker.
//! Elemental Appeal {R}{R}{R}{R}
//! Sorcery
//!
//! Kicker {5} (You may pay an additional {5} as you cast this spell.)
//! Create a 7/1 red Elemental creature token with trample and haste. Exile it at the beginning of
//! the next end step. If this spell was kicked, that creature gets +7/+0 until end of turn.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Elemental Appeal
static ELEMENTAL: CardDef = Token::ElementalToken
    .keywords(Keywords::TRAMPLE.union(Keywords::HASTE))
    .card();

pub static CARD: CardDef = Printed::ElementalAppeal
    .abilities(&[
        Ability::spell().effect(&sequence(&[
            create_tokens(you(), &ELEMENTAL, 1),
            delay_with(1, those()),
            if_then(
                Condition::Paid(CastingKind::Kicker),
                &modify(
                    those(),
                    &[Modification::ModifyPt(7, 0)],
                    Duration::EndOfTurn,
                ),
            ),
        ])),
        Ability::triggered(&Trigger::step(TurnStep::End, Players::EachPlayer).next())
            .effect(&exile(carried_object())),
    ])
    .casting(&[CastingOption::Kicker {
        cost: mana("{5}"),
        min_x: 0,
        parts: &[],
    }])
    .card()
    .creating(&[&ELEMENTAL]);
