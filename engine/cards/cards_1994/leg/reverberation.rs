// Generated from the card store by `just card header`: notes go below the end marker.
//! Reverberation {2}{U}{U}
//! Instant
//!
//! All damage that would be dealt this turn by target sorcery spell is dealt to that spell's
//! controller instead.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::SpecIx;

/// "All damage that would be dealt this turn by target sorcery spell."
const BY_THE_SORCERY: &DamageMatch = &DamageMatch {
    source: Filter::OneOf(&Objects::Target(SpecIx::new(0))),
    to: None,
    combat: None,
};

pub static CARD: CardDef = Printed::Reverberation
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::Spell,
            Filter::Types(Types::SORCERY),
        ))
        .effect(&Effect::ReplaceDamage {
            matching: BY_THE_SORCERY,
            rewrite: Rewrite::RedirectAllToController,
            duration: Duration::EndOfTurn,
        })])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const REVERBERATION: &str = Card::Reverberation;
    const ISLAND: &str = Card::Island;
    const MOUNTAIN: &str = Card::Mountain;

    /// P1's main phase, with Reverberation in P0's hand and the mana for it.
    const fn theirs(name: &'static str) -> Scenario {
        Scenario::new(name)
            .at(2, P1, TurnStep::PrecombatMain)
            .hand(P0, &[REVERBERATION])
    }

    pub const SCENARIOS: &[Scenario] = &[
        theirs("a sorcery aimed at you deals its damage to its controller")
            .interaction(&[Card::LavaAxe])
            .battlefield(P0, &[ISLAND; 4])
            .battlefield(P1, &[MOUNTAIN; 5])
            .hand(P1, &[Card::LavaAxe])
            .actions(&[
                THEM.casts(Card::LavaAxe),
                THEM.targets_player(ME),
                ME.casts(REVERBERATION),
                Resolve,
                ME.life(20),
                THEM.life(15),
            ]),
        // A ruling: "that player [will] take damage equal to the sum of all damage inflicted by the
        // spell". Earthquake would deal 2 to each of two players and two creatures.
        theirs("what the sorcery would deal to everything adds up on its controller")
            .interaction(&[Card::Earthquake])
            .battlefield(P0, &[ISLAND, ISLAND, ISLAND, ISLAND, Prop::Vanilla])
            .battlefield(P1, &[MOUNTAIN, MOUNTAIN, MOUNTAIN, Prop::Vanilla])
            .hand(P1, &[Card::Earthquake])
            .actions(&[
                THEM.casts(Card::Earthquake),
                THEM.x(2),
                ME.casts(REVERBERATION),
                Resolve,
                ME.life(20),
                THEM.life(12),
                ME.controls(Prop::Vanilla, 1),
                THEM.controls(Prop::Vanilla, 1),
            ]),
        theirs("another sorcery cast that turn is not changed")
            .interaction(&[Card::LavaAxe, Card::LavaSpike])
            .battlefield(P0, &[ISLAND; 4])
            .battlefield(P1, &[MOUNTAIN; 6])
            .hand(P1, &[Card::LavaAxe, Card::LavaSpike])
            .actions(&[
                THEM.casts(Card::LavaAxe),
                THEM.targets_player(ME),
                ME.casts(REVERBERATION),
                Resolve,
                THEM.casts(Card::LavaSpike),
                THEM.targets_player(ME),
                Resolve,
                ME.life(17),
                THEM.life(15),
            ]),
    ];
}
