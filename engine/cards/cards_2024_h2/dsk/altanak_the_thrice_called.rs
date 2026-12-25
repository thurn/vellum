// Generated from the card store by `just card header`: notes go below the end marker.
//! Altanak, the Thrice-Called {5}{G}{G}
//! Legendary Creature — Insect Beast, 9/9
//!
//! Trample
//! Whenever Altanak becomes the target of a spell or ability an opponent controls, draw a card.
//! {1}{G}, Discard this card: Return target land card from your graveyard to the battlefield
//! tapped.
// End of the generated card header.
// Provisional (proof, oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::PutOnto;

pub static CARD: CardDef = Printed::AltanakTheThriceCalled
    .keywords(Keywords::TRAMPLE)
    .abilities(&[
        Ability::triggered(
            &const {
                Trigger::of(
                    vellum_card::TriggerEvent::BecomesTargetOfSpellOrAbility,
                    vellum_card::Subject::This,
                )
                .whose(Players::EachOpponent)
            },
        )
        .effect(&draw(you(), 1)),
        Ability::activated(Cost::of(mana("{1}{G}"), &[CostPart::DISCARD]))
            .in_hand()
            .target(&TargetSpec::one(
                TargetKind::GraveyardCard,
                Filter::All(&[Filter::Types(Types::LAND), Filter::Whose(&Players::You)]),
            ))
            .effect(&put_onto_battlefield(&PutOnto {
                objects: target(),
                under: None,
                tapped: true,
                linked: false,
                attacking: None,
                counters: &[],
                changed: &[],
                attacking_if: None,
                counters_if: None,
            })),
    ])
    .card();
