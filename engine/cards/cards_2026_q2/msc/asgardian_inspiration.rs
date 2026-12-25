// Generated from the card store by `just card header`: notes go below the end marker.
//! Asgardian Inspiration {R}
//! Sorcery
//!
//! Exile the top card of your library. You may play it this turn.
//! Whenever a source you control deals noncombat damage to an opponent, you may pay {2}. If you do,
//! return this card from your graveyard to your hand.
// End of the generated card header.
// Provisional (unread f1c9b6e5fcbb, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::{Dealing, DealtTo, Subject};

pub static CARD: CardDef = Printed::AsgardianInspiration
    .abilities(&[
        Ability::spell().effect(&sequence(&[
            exile(top_of_library(&you(), 1)),
            permit_cast(
                you(),
                those(),
                Duration::EndOfTurn,
                CastTerms::PLAIN.played().worded_this_turn(),
            ),
        ])),
        Ability::triggered(
            &Trigger::deals_damage(
                Subject::A(Filter::Whose(&Players::You)),
                Dealing::Noncombat,
                DealtTo::Player,
            )
            .whose(Players::EachOpponent),
        )
        .in_graveyard()
        .effect(&sequence(&[
            may_pay(you(), mana("{2}")),
            if_then(if_you_do(), &return_to_hand(this())),
        ])),
    ])
    .wordings(&[Wording::of(0).refers(&[(0, Reference::It)])])
    .card();
