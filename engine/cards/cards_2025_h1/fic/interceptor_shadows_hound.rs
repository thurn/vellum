// Generated from the card store by `just card header`: notes go below the end marker.
//! Interceptor, Shadow's Hound {2}{B}{B}
//! Legendary Creature — Dog, 4/3
//!
//! Menace
//! Assassins you control have menace.
//! Whenever you attack with one or more legendary creatures, you may pay {2}{B}. If you do, return
//! this card from your graveyard to the battlefield tapped and attacking.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::Defenders;

pub static CARD: CardDef = Printed::InterceptorShadowsHound
    .keywords(Keywords::MENACE)
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: permanents(Filter::All(&[
                Filter::Whose(&Players::You),
                Filter::Subtype(Subtype::Assassin),
            ])),
            condition: None,
            modifications: &[Modification::AddKeywords(Keywords::MENACE)],
        }),
        Ability::triggered(&Trigger::attack_with(
            Players::You,
            Filter::All(&[Filter::Supertypes(Supertypes::LEGENDARY), creature()]),
            Declared::at_least(1),
        ))
        .in_graveyard()
        .effect(&sequence(&[
            may_pay(you(), mana("{2}{B}")),
            if_then(
                if_you_do(),
                &put_onto_battlefield(&PutOnto {
                    objects: this(),
                    under: None,
                    tapped: true,
                    linked: false,
                    attacking: Some(Attacking::Players(Defenders::EachOpponent)),
                    counters: &[],
                    changed: &[],
                    attacking_if: None,
                    counters_if: None,
                }),
            ),
        ])),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
