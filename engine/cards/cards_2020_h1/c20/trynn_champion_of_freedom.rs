// Generated from the card store by `just card header`: notes go below the end marker.
//! Trynn, Champion of Freedom {3}{W}
//! Legendary Creature — Human Soldier, 3/3
//!
//! Partner with Silvar, Devourer of the Free (When this creature enters, target player may put
//! Silvar into their hand from their library, then shuffle.)
//! At the beginning of your end step, if you attacked this turn, create a 1/1 white Human Soldier
//! creature token.
// End of the generated card header.
// Provisional (unread 5f5ed3c44744, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Trynn, Champion of Freedom
static HUMAN_SOLDIER: CardDef = Token::HumanSoldierToken.card();

pub static CARD: CardDef = Printed::TrynnChampionOfFreedom
    .abilities(&[
        Ability::commander_keyword(CommanderKeyword::PartnerWith(
            "Silvar, Devourer of the Free",
        )),
        partner_with_trigger(&may(
            target_player(),
            &partner_with_search("Silvar, Devourer of the Free"),
        )),
        Ability::triggered(&Trigger::step(TurnStep::End, Players::You))
            .only_if(&Condition::Compare(
                Amount::Tally(Players::You, Tally::AttackersDeclared, Span::ThisTurn),
                Comparison::AtLeast,
                Amount::Fixed(1),
            ))
            .effect(&create_tokens(you(), &HUMAN_SOLDIER, 1)),
    ])
    .card()
    .creating(&[&HUMAN_SOLDIER]);
