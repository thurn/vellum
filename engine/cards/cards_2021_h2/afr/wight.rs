// Generated from the card store by `just card header`: notes go below the end marker.
//! Wight {1}{B}
//! Creature — Zombie Soldier, 3/2
//!
//! This creature enters tapped.
//! Life Drain — Whenever a creature dealt damage by this creature this turn dies, create a tapped
//! 2/2 black Zombie creature token and exile that card.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const TRIGGER_0: Trigger = Trigger::of(
    TriggerEvent::Dies,
    vellum_card::Subject::A(Filter::All(&[
        Filter::Types(Types::CREATURE),
        Filter::DealtDamageByThisThisTurn,
    ])),
);
static ZOMBIE: CardDef = Token::ZombieTokenB.card();

pub static CARD: CardDef = Printed::Wight
    .abilities(&[
        Ability::replacing(&Replacement::ENTERS_TAPPED),
        Ability::triggered(&TRIGGER_0).effect(&sequence(&[
            create_tapped_tokens(you(), &ZOMBIE, 1),
            exile(Objects::TriggeredOnIn(Zone::Graveyard)),
        ])),
    ])
    .wordings(&[Wording::of(1)
        .joined(&[Join::And])
        .refers(&[(1, Reference::That(ReferenceNoun::Card))])])
    .flavor_words(&[FlavorWord::new(1, "Life Drain")])
    .card()
    .creating(&[&ZOMBIE]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const WIGHT: &str = Card::Wight;
    /// A 0/2, which dies in combat with the 3/2 Wight and doesn't kill it.
    const THOPTER: &str = Prop::ColorlessCreature;
    const ZOMBIE_TOKEN: &str = "Zombie Token";

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new(
                "a creature it damaged is exiled as it dies, and a tapped Zombie arrives",
            )
            .battlefield(P0, &[WIGHT])
            .battlefield(P1, &[THOPTER])
            .actions(&[
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.attacks_with(WIGHT),
                THEM.chooses(DecisionKind::Blocker, THOPTER),
                advance_to(1, TurnStep::EndOfCombat),
                THEM.has(Zone::Exile, THOPTER, 1),
                THEM.has(Zone::Graveyard, THOPTER, 0),
                ME.controls(ZOMBIE_TOKEN, 1),
                ME.tapped(ZOMBIE_TOKEN, 1),
            ]),
        ];
}
