// Generated from the card store by `just card header`: notes go below the end marker.
//! Unshakable Tail {2}{B}
//! Creature — Zombie Detective, 3/2
//!
//! When this creature enters and at the beginning of your upkeep, surveil 1.
//! Whenever one or more creature cards are put into your graveyard from your library, investigate.
//! (Create a Clue token. It's an artifact with "{2}, Sacrifice this token: Draw a card.")
//! {2}, Sacrifice a Clue: Return this card from your graveyard to your hand.
// End of the generated card header.
// Provisional (unread bda169c5902e, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::investigate;
static JOINED_EFFECT_0: Effect = surveil(you(), 1);

pub static CARD: CardDef = Printed::UnshakableTail
    .abilities(&[
        when_enters(&JOINED_EFFECT_0),
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You))
            .effect(&JOINED_EFFECT_0)
            .in_paragraph_before(),
        Ability::triggered(
            &const {
                Trigger::of(
                    vellum_card::TriggerEvent::PutIntoGraveyard {
                        from: Some(Zone::Library),
                    },
                    vellum_card::Subject::A(Filter::Types(Types::CREATURE)),
                )
                .whose(Players::You)
                .batched()
            },
        )
        .effect(&investigate()),
        Ability::activated(Cost::of(
            mana("{2}"),
            &[CostPart::sacrifice(Filter::Subtype(Subtype::Clue))],
        ))
        .in_graveyard()
        .effect(&return_to_hand(this())),
    ])
    .card()
    .creating(&[&crate::tokens::CLUE]);
