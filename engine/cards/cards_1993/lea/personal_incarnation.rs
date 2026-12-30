// Generated from the card store by `just card header`: notes go below the end marker.
//! Personal Incarnation {3}{W}{W}{W}
//! Creature — Avatar Incarnation, 6/6
//!
//! {0}: The next 1 damage that would be dealt to this creature this turn is dealt to its owner
//! instead. Only this creature's owner may activate this ability.
//! When this creature dies, its owner loses half their life, rounded up.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const DAMAGE_TO_THIS: &DamageMatch = &DamageMatch {
    source: Filter::Any,
    to: Some(Recipients::Permanents(Objects::This)),
    combat: None,
};

pub static CARD: CardDef = Printed::PersonalIncarnation
    .abilities(&[
        Ability::activated(Cost::mana(mana("{0}")))
            .owner_only()
            .effect(&Effect::ReplaceDamage {
                matching: DAMAGE_TO_THIS,
                rewrite: Rewrite::RedirectNext {
                    amount: vellum_card::RedirectedAmount::Fixed(1),
                    to: Recipients::Players(Players::OwnerOf(Objects::This)),
                    choose_source: false,
                },
                duration: Duration::EndOfTurn,
            }),
        Ability::triggered(&Trigger::DIES).effect(&Effect::LoseLife {
            player: Players::OwnerOf(Objects::This),
            amount: Amount::Half {
                of: &Amount::Life(Players::OwnerOf(Objects::This)),
                round_up: true,
            },
        }),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
