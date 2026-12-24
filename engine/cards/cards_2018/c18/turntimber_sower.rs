// Generated from the card store by `just card header`: notes go below the end marker.
//! Turntimber Sower {2}{G}
//! Creature — Elf Druid, 3/3
//!
//! Whenever one or more land cards are put into your graveyard from anywhere, create a 0/1 green
//! Plant creature token.
//! {G}, Sacrifice three creatures: Return target land card from your graveyard to your hand.
// End of the generated card header.
// Provisional (unread d132b65e5193, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Turntimber Sower
static PLANT: CardDef = Token::PlantToken.card();

pub static CARD: CardDef = Printed::TurntimberSower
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
        .effect(&create_tokens(you(), &PLANT, 1)),
        Ability::activated(Cost::of(
            mana("{G}"),
            &[CostPart::sacrifice_n(Filter::Types(Types::CREATURE), 3)],
        ))
        .target(&TargetSpec::one(
            TargetKind::GraveyardCard,
            Filter::All(&[Filter::Types(Types::LAND), Filter::Whose(&Players::You)]),
        ))
        .effect(&return_to_hand(target())),
    ])
    .card()
    .creating(&[&PLANT]);
