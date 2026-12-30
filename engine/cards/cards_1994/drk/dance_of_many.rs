// Generated from the card store by `just card header`: notes go below the end marker.
//! Dance of Many {U}{U}
//! Enchantment
//!
//! When this enchantment enters, create a token that's a copy of target nontoken creature.
//! When this enchantment leaves the battlefield, exile the token.
//! When the token leaves the battlefield, sacrifice this enchantment.
//! At the beginning of your upkeep, sacrifice this enchantment unless you pay {U}{U}.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef =
    Printed::DanceOfMany
        .abilities(&[
            Ability::triggered(&Trigger::ENTERS)
                .target(&TargetSpec::one(
                    TargetKind::Permanent,
                    Filter::All(&[nontoken(), Filter::Types(Types::CREATURE)]),
                ))
                .effect(&create_copy(you(), target())),
            Ability::triggered(&Trigger::LEAVES)
                .effect(&exile(permanents(Filter::CreatedWithThis))),
            Ability::triggered(&Trigger::of(
                vellum_card::TriggerEvent::Leaves,
                vellum_card::Subject::A(Filter::CreatedWithThis),
            ))
            .effect(&sacrifice(this())),
            Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You))
                .effect(&unless_pays(&sacrifice(this()), you(), mana("{U}{U}"))),
        ])
        .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const DANCE: &str = Card::DanceOfMany;

    /// Player 0 can cast Dance of Many on player 1's creature, the only one it can copy, and player
    /// 1 can return a permanent of player 0 to their hand.
    const fn copying(name: &'static str) -> Scenario {
        Scenario::new(name)
            .hand(P0, &[DANCE])
            .battlefield(P0, &[Card::Island, Card::Island])
            .library(P0, &[Card::Island; 3])
            .battlefield(
                P1,
                &[Prop::Vanilla, Card::Island, Card::Island, Card::Island],
            )
            .hand(P1, &[Prop::Removal])
            .library(P1, &[Card::Island; 3])
    }

    pub const SCENARIOS: &[Scenario] = &[
        copying("Dance of Many is sacrificed unpaid, and its token is exiled").actions(&[
            ME.casts(DANCE),
            Resolve,
            Resolve,
            ME.controls(Prop::Vanilla, 1),
            advance_to(2, TurnStep::BeginningOfCombat),
            THEM.passes(),
            THEM.done_attacking(),
            advance_to(3, TurnStep::Upkeep),
            Resolve,
            ME.no(),
            ME.has(Zone::Graveyard, DANCE, 1),
            Resolve,
            ME.controls(Prop::Vanilla, 0),
            THEM.controls(Prop::Vanilla, 1),
        ]),
        // The copied creature leaves first, which changes nothing.
        copying("Dance of Many is sacrificed when its token leaves, not the copied creature")
            .hand(P0, &[DANCE, Prop::Removal])
            .battlefield(P0, &[Card::Island; 5])
            .actions(&[
                ME.casts(DANCE),
                Resolve,
                Resolve,
                ME.casts(Prop::Removal),
                Resolve,
                THEM.has(Zone::Hand, Prop::Vanilla, 1),
                ME.controls(Prop::Vanilla, 1),
                ME.controls(DANCE, 1),
                advance_to(2, TurnStep::PrecombatMain),
                THEM.casts(Prop::Removal),
                THEM.targets(Prop::Vanilla),
                Resolve,
                ME.controls(Prop::Vanilla, 0),
                Resolve,
                ME.has(Zone::Graveyard, DANCE, 1),
            ]),
        // Its second ability finds no token. The first then makes one that nothing exiles.
        copying("Dance of Many leaves before its token is made, and the token stays").actions(&[
            ME.casts(DANCE),
            Resolve,
            ME.passes(),
            THEM.casts(Prop::Removal),
            Resolve,
            ME.has(Zone::Hand, DANCE, 1),
            Resolve,
            stack(0),
            ME.controls(Prop::Vanilla, 1),
        ]),
    ];
}
