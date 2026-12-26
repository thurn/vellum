// Generated from the card store by `just card header`: notes go below the end marker.
//! The Tarrasque {6}{G}{G}{G}
//! Legendary Creature — Dinosaur, 10/10
//!
//! The Tarrasque has haste and ward {10} as long as it was cast.
//! Whenever The Tarrasque attacks, it fights target creature defending player controls.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
pub static CARD: CardDef = Printed::TheTarrasque
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::This,
            condition: Some(Condition::Cast(Objects::This)),
            modifications: &[
                Modification::AddKeywords(Keywords::HASTE),
                Modification::grant(0),
            ],
        }),
        Ability::triggered(&Trigger::ATTACKS)
            .target(&TargetSpec::one(TargetKind::Permanent, creature()).that_player_controls())
            .effect(&fight(this(), target())),
    ])
    .wordings(&[Wording::of(1).refers(&[(1, Reference::It)])])
    .grants(&[Ability::ward(Cost::mana(mana("{10}")))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const TARRASQUE: &str = Card::TheTarrasque;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("The Tarrasque that was cast attacks at once and fights")
            .battlefield(P0, &[Card::Forest; 9])
            .battlefield(P1, &[Card::HillGiant])
            .hand(P0, &[TARRASQUE])
            .actions(&[
                ME.casts(TARRASQUE),
                Resolve,
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.attacks_with(TARRASQUE),
                Resolve,
                THEM.has(Zone::Graveyard, Card::HillGiant, 1),
                ME.controls(TARRASQUE, 1),
            ]),
        Scenario::new("The Tarrasque that was cast has ward")
            .interaction(&[Card::Murder])
            .battlefield(P0, &[Card::Forest; 9])
            .battlefield(P1, &[Card::Swamp; 3])
            .hand(P0, &[TARRASQUE])
            .hand(P1, &[Card::Murder])
            .actions(&[
                ME.casts(TARRASQUE),
                Resolve,
                ME.passes(),
                THEM.casts(Card::Murder),
                THEM.has(Zone::Graveyard, Card::Murder, 1),
                ME.controls(TARRASQUE, 1),
            ]),
        Scenario::new("The Tarrasque put onto the battlefield without being cast has no ward")
            .interaction(&[Card::Murder, Card::Zombify])
            .battlefield(P0, &[Card::Swamp; 4])
            .battlefield(P1, &[Card::Swamp; 3])
            .graveyard(P0, &[TARRASQUE])
            .hand(P0, &[Card::Zombify])
            .hand(P1, &[Card::Murder])
            .actions(&[
                ME.casts(Card::Zombify),
                Resolve,
                ME.passes(),
                THEM.casts(Card::Murder),
                ME.has(Zone::Graveyard, TARRASQUE, 1),
            ]),
    ];
}
