// Generated from the card store by `just card header`: notes go below the end marker.
//! Jidoor, Aristocratic Capital
//! Land — Town
//!
//! This land enters tapped.
//! {T}: Add {U}.
//!
//! Overture {4}{U}{U}
//! Sorcery — Adventure
//!
//! Target opponent mills half their library, rounded down. (Then exile this card. You may play the
//! land later from exile.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = card_with_shape(
    Card::JidoorAristocraticCapital,
    PrintedShape::JidoorAristocraticCapital,
    &[
        Printed::JidoorAristocraticCapital.abilities(&[
            Ability::replacing(&Replacement::ENTERS_TAPPED),
            Ability::tap_for_mana(ManaSet::one(ManaColor::Blue)),
        ]),
        Printed::Overture.abilities(&[Ability::spell().target(&TargetSpec::opponent()).effect(
            &for_each_player(
                target_player(),
                &Effect::Mill {
                    player: that_player(),
                    count: Amount::Half {
                        of: &Amount::Count(&library_of(&Players::ThatPlayer)),
                        round_up: false,
                    },
                },
            ),
        )]),
    ],
);
