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
            condition: Some(Condition::WasCast(Objects::This)),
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

    /// P0 takes The Tarrasque's spell on their own turn, as P1 casts it with Vedalken Orrery.
    const fn taken(name: &'static str) -> Scenario {
        Scenario::new(name)
            .battlefield(P0, &[Card::Island; 6])
            .battlefield(
                P1,
                &[
                    Card::VedalkenOrrery,
                    Card::Forest,
                    Card::Forest,
                    Card::Forest,
                    Card::Forest,
                    Card::Forest,
                    Card::Forest,
                    Card::Forest,
                    Card::Forest,
                    Card::Forest,
                    Card::Swamp,
                    Card::Swamp,
                    Card::Swamp,
                    Card::HillGiant,
                ],
            )
            .hand(P0, &[Card::Aethersnatch])
            .hand(P1, &[TARRASQUE, Card::Murder])
    }

    pub const SCENARIOS: &[Scenario] = &[
        taken("The Tarrasque taken as a spell was still cast, so it attacks at once")
            .interaction(&[Card::Aethersnatch, Card::VedalkenOrrery, Card::Murder])
            .actions(&[
                THEM.casts(TARRASQUE),
                THEM.passes(),
                ME.casts(Card::Aethersnatch),
                Resolve,
                Resolve,
                ME.controls(TARRASQUE, 1),
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.passes(),
                THEM.passes(),
                ME.attacks_with(TARRASQUE),
                Resolve,
                THEM.has(Zone::Graveyard, Card::HillGiant, 1),
            ]),
        taken("The Tarrasque taken as a spell has ward")
            .interaction(&[Card::Aethersnatch, Card::VedalkenOrrery, Card::Murder])
            .actions(&[
                THEM.casts(TARRASQUE),
                THEM.passes(),
                ME.casts(Card::Aethersnatch),
                Resolve,
                Resolve,
                ME.passes(),
                THEM.casts(Card::Murder),
                THEM.targets(TARRASQUE),
                THEM.has(Zone::Graveyard, Card::Murder, 1),
                ME.controls(TARRASQUE, 1),
            ]),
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
