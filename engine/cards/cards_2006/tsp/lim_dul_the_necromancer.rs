// Generated from the card store by `just card header`: notes go below the end marker.
//! Lim-Dûl the Necromancer {5}{B}{B}
//! Legendary Creature — Human Wizard, 4/4
//!
//! Whenever a creature an opponent controls dies, you may pay {1}{B}. If you do, return that card
//! to the battlefield under your control. If it's a creature, it's a Zombie in addition to its
//! other creature types.
//! {1}{B}: Regenerate target Zombie.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

use vellum_card::Subject;

static AS_A_ZOMBIE: PutOnto = PutOnto {
    objects: Objects::TriggeredOnIn(Zone::Graveyard),
    under: Some(Players::You),
    tapped: false,
    linked: false,
    attacking: None,
    counters: &[],
    changed: &[Modification::AddSubtype(Subtype::Zombie)],
    attacking_if: None,
    counters_if: None,
};

pub static CARD: CardDef = Printed::LimDulTheNecromancer
    .abilities(&[
        Ability::triggered(&Trigger::of(
            TriggerEvent::Dies,
            Subject::A(Filter::All(&[
                creature(),
                Filter::Whose(&Players::EachOpponent),
            ])),
        ))
        .effect(&sequence(&[
            may_pay(you(), mana("{1}{B}")),
            if_then(if_you_do(), &put_onto_battlefield(&AS_A_ZOMBIE)),
        ])),
        Ability::activated(Cost::mana(mana("{1}{B}")))
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::Subtype(Subtype::Zombie),
            ))
            .effect(&regenerate(target())),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
