// Generated from the card store by `just card header`: notes go below the end marker.
//! Andúril, Flame of the West {3}
//! Legendary Artifact — Equipment
//!
//! Equipped creature gets +3/+1.
//! Whenever equipped creature attacks, create two tapped 1/1 white Spirit creature tokens with
//! flying. If that creature is legendary, instead create two of those tokens that are tapped and
//! attacking.
//! Equip {2}
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
static SPIRIT: CardDef = Token::SpiritTokenW.keywords(Keywords::FLYING).card();

pub static CARD: CardDef = Printed::AndurilFlameOfTheWest
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::ModifyPt(3, 1)],
        }),
        Ability::triggered(&Trigger::of(
            TriggerEvent::Attacks,
            vellum_card::Subject::AttachedTo,
        ))
        .effect(&if_else(
            Condition::Is(
                Objects::TriggeredOn,
                Filter::Supertypes(Supertypes::LEGENDARY),
            ),
            &create_attacking_tokens(you(), &SPIRIT, 2, Players::EachOpponent),
            &create_tapped_tokens(you(), &SPIRIT, 2),
        )),
        Ability::equip(mana("{2}")),
    ])
    .card()
    .creating(&[&SPIRIT]);
