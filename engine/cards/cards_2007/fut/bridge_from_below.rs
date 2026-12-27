// Generated from the card store by `just card header`: notes go below the end marker.
//! Bridge from Below {B}{B}{B}
//! Enchantment
//!
//! Whenever a nontoken creature is put into your graveyard from the battlefield, if this card is in
//! your graveyard, create a 2/2 black Zombie creature token.
//! When a creature is put into an opponent's graveyard from the battlefield, if this card is in
//! your graveyard, exile this card.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Bridge from Below
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::PutIntoGraveyard {
        from: Some(Zone::Battlefield),
    },
    vellum_card::Subject::A(Filter::All(&[
        Filter::Types(Types::CREATURE),
        Filter::Not(&Filter::Token),
    ])),
)
.whose(Players::You);
static ZOMBIE: CardDef = Token::ZombieToken.card();

pub static CARD: CardDef = Printed::BridgeFromBelow
    .abilities(&[
        Ability::triggered(&TRIGGER_0)
            .in_graveyard()
            .only_if(&exists(&this_card_in_graveyard()))
            .effect(&create_tokens(you(), &ZOMBIE, 1)),
        Ability::triggered(
            &const {
                Trigger::of(
                    vellum_card::TriggerEvent::PutIntoGraveyard {
                        from: Some(Zone::Battlefield),
                    },
                    vellum_card::Subject::A(Filter::Types(Types::CREATURE)),
                )
                .whose(Players::EachOpponent)
            },
        )
        .in_graveyard()
        .only_if(&exists(&this_card_in_graveyard()))
        .effect(&exile(this())),
    ])
    .wordings(&[Wording::of(1).refers(&[(1, Reference::Name)])])
    .card()
    .creating(&[&ZOMBIE]);
