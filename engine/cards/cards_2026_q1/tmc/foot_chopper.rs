// Generated from the card store by `just card header`: notes go below the end marker.
//! Foot Chopper {1}{B}
//! Artifact — Equipment
//!
//! When this Equipment enters, create a 1/1 black Ninja creature token, then attach this Equipment
//! to it.
//! Equipped creature has flying.
//! Whenever equipped creature deals combat damage to a player, you may sacrifice it. If you do,
//! draw cards equal to its power.
//! Equip {2}
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::{Dealing, DealtTo, Subject};

// Token printings as made by: Foot Chopper
static NINJA: CardDef = Token::NinjaToken.card();

pub static CARD: CardDef = Printed::FootChopper
    .abilities(&[
        when_enters(&sequence(&[
            create_tokens(you(), &NINJA, 1),
            attach(this(), those()),
        ])),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[Modification::AddKeywords(Keywords::FLYING)],
        }),
        Ability::triggered(
            &const { Trigger::deals_damage(Subject::AttachedTo, Dealing::Combat, DealtTo::Player) },
        )
        .effect(&sequence(&[
            may(you(), &sacrifice(Objects::TriggeredOn)),
            if_then(
                if_you_do(),
                &Effect::Draw {
                    player: you(),
                    count: Amount::Power(Objects::Sacrificed),
                },
            ),
        ])),
        Ability::equip(mana("{2}")),
    ])
    .wordings(&[
        Wording::of(0)
            .joined(&[Join::Then])
            .refers(&[(1, Reference::Name), (2, Reference::It)]),
        Wording::of(2).refers(&[(1, Reference::It)]),
    ])
    .card()
    .creating(&[&NINJA]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
