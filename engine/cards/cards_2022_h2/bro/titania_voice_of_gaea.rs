// Generated from the card store by `just card header`: notes go below the end marker.
//! Titania, Voice of Gaea {1}{G}{G}
//! Legendary Creature — Elemental, 3/4
//!
//! Reach
//! Whenever one or more land cards are put into your graveyard from anywhere, you gain 2 life.
//! At the beginning of your upkeep, if there are four or more land cards in your graveyard and you
//! both own and control Titania, Voice of Gaea and a land named Argoth, Sanctum of Nature, exile
//! them, then meld them into Titania, Gaea Incarnate.
// End of the generated card header.
// Provisional (unread 6ff7c0bc5572, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = card_with_shape(
    Card::TitaniaVoiceOfGaea,
    PrintedShape::TitaniaVoiceOfGaea,
    &[Printed::TitaniaVoiceOfGaea
        .keywords(Keywords::REACH)
        .abilities(&[
            Ability::triggered(
                &const {
                    Trigger::of(
                        vellum_card::TriggerEvent::PutIntoGraveyard { from: None },
                        vellum_card::Subject::A(Filter::Types(Types::LAND)),
                    )
                    .whose(Players::You)
                    .batched()
                },
            )
            .effect(&gain_life(you(), 2)),
            Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You))
                .only_if(&Condition::All(&[
                    Condition::Compare(
                        Amount::Count(&cards_in(
                            Zone::Graveyard,
                            &Players::You,
                            Filter::Types(Types::LAND),
                        )),
                        Comparison::AtLeast,
                        Amount::Fixed(4),
                    ),
                    own_and_control_meld_pair(Filter::Types(Types::LAND)),
                ]))
                .effect(&meld(Filter::Types(Types::LAND))),
        ])],
);
