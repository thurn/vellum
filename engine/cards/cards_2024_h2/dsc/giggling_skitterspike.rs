// Generated from the card store by `just card header`: notes go below the end marker.
//! Giggling Skitterspike {4}
//! Artifact Creature — Toy, 1/1
//!
//! Indestructible
//! Whenever this creature attacks, blocks, or becomes the target of a spell, it deals damage equal
//! to its power to each opponent.
//! {5}: Monstrosity 5. (If this creature isn't monstrous, put five +1/+1 counters on it and it
//! becomes monstrous.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
static JOINED_EFFECT_0: Effect = Effect::DealDamage {
    to: Recipients::Players(each_opponent()),
    amount: Amount::Power(Objects::This),
};

pub static CARD: CardDef = Printed::GigglingSkitterspike
    .keywords(Keywords::INDESTRUCTIBLE)
    .abilities(&[
        whenever_attacks(&JOINED_EFFECT_0),
        Ability::triggered(&Trigger::BLOCKS)
            .effect(&JOINED_EFFECT_0)
            .in_paragraph_before(),
        Ability::triggered(
            &const {
                Trigger::of(
                    vellum_card::TriggerEvent::BecomesTargetOfSpell,
                    vellum_card::Subject::This,
                )
            },
        )
        .effect(&JOINED_EFFECT_0)
        .in_paragraph_before(),
        Ability::activated(Cost::mana(mana("{5}"))).effect(&monstrosity(5)),
    ])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::It), (2, Reference::It)])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
