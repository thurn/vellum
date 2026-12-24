// Generated from the card store by `just card header`: notes go below the end marker.
//! Aragorn, the Uniter {R}{G}{W}{U}
//! Legendary Creature — Human Noble, 5/5
//!
//! Whenever you cast a white spell, create a 1/1 white Human Soldier creature token.
//! Whenever you cast a blue spell, scry 2.
//! Whenever you cast a red spell, Aragorn deals 3 damage to target opponent.
//! Whenever you cast a green spell, target creature gets +4/+4 until end of turn.
// End of the generated card header.
// Provisional (unread c8c8d2846e64, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Aragorn, the Uniter
static HUMAN_SOLDIER: CardDef = Token::HumanSoldierToken.card();

pub static CARD: CardDef = Printed::AragornTheUniter
    .abilities(&[
        Ability::triggered(&Trigger::casts(Players::You, Filter::Colors(Colors::WHITE)))
            .effect(&create_tokens(you(), &HUMAN_SOLDIER, 1)),
        Ability::triggered(&Trigger::casts(Players::You, Filter::Colors(Colors::BLUE)))
            .effect(&scry(you(), 2)),
        Ability::triggered(&Trigger::casts(Players::You, Filter::Colors(Colors::RED)))
            .target(&TargetSpec::opponent())
            .effect(&deal_damage_to(target_player(), 3)),
        Ability::triggered(&Trigger::casts(Players::You, Filter::Colors(Colors::GREEN)))
            .target(&TargetSpec::creature())
            .effect(&modify(
                target(),
                &[Modification::ModifyPt(4, 4)],
                Duration::EndOfTurn,
            )),
    ])
    .card()
    .creating(&[&HUMAN_SOLDIER]);
