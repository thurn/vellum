// Generated from the card store by `just card header`: notes go below the end marker.
//! Ace, Fearless Rebel {3}{G}
//! Legendary Creature — Human Rebel, 2/2
//!
//! Nitro-9 — Whenever Ace attacks, you may sacrifice an artifact. When you do, put a +1/+1 counter
//! on Ace, then it fights up to one target creature defending player controls.
//! Doctor's companion (You can have two commanders if the other is the Doctor.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AceFearlessRebel
    .abilities(&[
        whenever_attacks(&sequence(&[
            may(
                you(),
                &sacrifice_chosen(you(), Filter::Types(Types::ARTIFACT), 1),
            ),
            reflexive(Condition::Did, 1),
        ])),
        Ability::triggered(&Trigger::REFLEXIVE)
            .target(
                &TargetSpec::up_to_one(TargetKind::Permanent, Filter::Types(Types::CREATURE))
                    .that_player_controls(),
            )
            .effect(&sequence(&[
                add_counters(this(), CounterKind::PlusOne, 1),
                fight(this(), target()),
            ])),
        Ability::commander_keyword(CommanderKeyword::DoctorsCompanion),
    ])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::Name), (2, Reference::It)])])
    .flavor_words(&[FlavorWord::new(0, "Nitro-9")])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const ACE: &str = Card::AceFearlessRebel;
    const TRINKET: &str = Card::Ornithopter;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("Ace fights a creature of the defending player")
            .battlefield(P0, &[ACE, TRINKET])
            .battlefield(P1, &[Card::GrizzlyBears])
            .actions(&[
                ME.attacks_with(ACE),
                ME.done_attacking(),
                Resolve,
                ME.yes(),
                ME.target_count(1),
                Resolve,
                ME.counters(ACE, CounterKind::PlusOne, 1),
                THEM.controls(Card::GrizzlyBears, 0),
            ]),
        // With no target chosen, the counter is still put on Ace.
        Scenario::new("Ace takes a counter with no creature to fight chosen")
            .battlefield(P0, &[ACE, TRINKET])
            .battlefield(P1, &[Card::GrizzlyBears])
            .actions(&[
                ME.attacks_with(ACE),
                ME.done_attacking(),
                Resolve,
                ME.yes(),
                ME.target_count(0),
                Resolve,
                ME.counters(ACE, CounterKind::PlusOne, 1),
                THEM.controls(Card::GrizzlyBears, 1),
            ]),
    ];
}
