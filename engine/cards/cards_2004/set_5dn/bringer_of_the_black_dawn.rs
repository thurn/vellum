// Generated from the card store by `just card header`: notes go below the end marker.
//! Bringer of the Black Dawn {7}{B}{B}
//! Creature — Bringer, 5/5
//!
//! You may pay {W}{U}{B}{R}{G} rather than pay this spell's mana cost.
//! Trample
//! At the beginning of your upkeep, you may pay 2 life. If you do, search your library for a card,
//! then shuffle and put that card on top.
// End of the generated card header.
// Provisional (unread 3e644e0b7404, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BringerOfTheBlackDawn
    .keywords(Keywords::TRAMPLE)
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You)).effect(&sequence(&[
            may_pay_cost(you(), Cost::of(ManaCost::NONE, &[CostPart::Life(2)])),
            if_then(
                if_you_do(),
                &search(you(), Filter::Any, Found::OnTopAfterShuffle),
            ),
        ])),
    ])
    .wordings(&[Wording::of(0).refers(&[(0, Reference::That(ReferenceNoun::Card))])])
    .casting(&[CastingOption::alternative(mana("{W}{U}{B}{R}{G}"), &[])])
    .card();
