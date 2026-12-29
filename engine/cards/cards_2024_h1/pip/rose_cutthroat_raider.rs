// Generated from the card store by `just card header`: notes go below the end marker.
//! Rose, Cutthroat Raider {2}{R}{R}
//! Legendary Artifact Creature — Robot, 3/2
//!
//! First strike
//! Raid — At end of combat on your turn, if you attacked this turn, create a Junk token for each
//! opponent you attacked. (It's an artifact with "{T}, Sacrifice this token: Exile the top card of
//! your library. You may play that card this turn. Activate only as a sorcery.")
//! Whenever you sacrifice a Junk, add {R}.
// End of the generated card header.
// Provisional (proof, oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::JUNK;

static SACRIFICES_JUNK: Trigger = Trigger::sacrifices(
    Players::You,
    vellum_card::Subject::A(Filter::Subtype(Subtype::Junk)),
);

pub static CARD: CardDef = Printed::RoseCutthroatRaider
    .keywords(Keywords::FIRST_STRIKE)
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::EndOfCombat, Players::You))
            .only_if(&Condition::AttackedThisTurn(you()))
            .effect(&create_tokens_arriving(
                you(),
                &JUNK,
                Amount::Tally(Players::You, Tally::OpponentsAttacked, Span::ThisTurn),
                Arrival::NONE,
            )),
        Ability::triggered(&SACRIFICES_JUNK).effect(&add_mana_of_kind(
            you(),
            ManaColor::Red,
            Amount::Fixed(1),
        )),
    ])
    .flavor_words(&[FlavorWord::new(0, "Raid")])
    .card()
    .creating(&[&JUNK]);
