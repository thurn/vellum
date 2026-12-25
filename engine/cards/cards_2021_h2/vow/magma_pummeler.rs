// Generated from the card store by `just card header`: notes go below the end marker.
//! Magma Pummeler {X}{R}{R}
//! Creature — Elemental, 0/0
//!
//! This creature enters with X +1/+1 counters on it.
//! If damage would be dealt to this creature while it has a +1/+1 counter on it, prevent that
//! damage and remove that many +1/+1 counters from it. When one or more counters are removed from
//! this creature this way, it deals that much damage to any target.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

use vellum_card::SpecIx;

pub static CARD: CardDef = Printed::MagmaPummeler
    .abilities(&[
        Ability::replacing(&Replacement::enters_with_counters(
            CounterKind::PlusOne,
            &Amount::X,
        )),
        Ability::replacing(&Replacement::prevents_damage_removing_counters(
            CounterKind::PlusOne,
            2,
        )),
        // "When one or more counters are removed from this creature this way".
        Ability::triggered(&Trigger::REFLEXIVE)
            .target(&TargetSpec::any_target())
            .effect(&Effect::DealDamage {
                to: Recipients::target(SpecIx::new(0)),
                amount: Amount::Carried,
            }),
    ])
    .wordings(&[Wording::of(1).refers(&[(5, Reference::It)])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const PUMMELER: &str = Card::MagmaPummeler;
    const BOLT: &str = Card::LightningBolt;
    const GIANT: &str = Card::BonecrusherGiant;
    const MENDING: &str = Card::MendingHands;
    const PREY: &str = Card::PreyUpon;
    const MOUNTAIN: Permanent = Permanent::new(Card::Mountain);
    const FIVE: Permanent = Permanent::new(PUMMELER).counters(CounterKind::PlusOne, 5);
    const TWO: Permanent = Permanent::new(PUMMELER).counters(CounterKind::PlusOne, 2);

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("Magma Pummeler loses a counter for each damage and deals that much")
            .interaction(&[BOLT])
            .permanents(P0, &[FIVE, MOUNTAIN])
            .hand(P0, &[BOLT])
            .actions(&[
                ME.casts(BOLT),
                ME.targets(PUMMELER),
                Resolve,
                ME.counters(PUMMELER, CounterKind::PlusOne, 2),
                ME.pt(PUMMELER, 2, 2),
                ME.targets_player(THEM),
                Resolve,
                THEM.life(17),
                ME.controls(PUMMELER, 1),
            ]),
        Scenario::new("Magma Pummeler deals only as much damage as it lost counters")
            .interaction(&[BOLT])
            .permanents(P0, &[TWO, MOUNTAIN])
            .hand(P0, &[BOLT])
            .actions(&[
                ME.casts(BOLT),
                ME.targets(PUMMELER),
                Resolve,
                ME.has(Zone::Graveyard, PUMMELER, 1),
                ME.targets_player(THEM),
                Resolve,
                THEM.life(18),
            ]),
        Scenario::new("Magma Pummeler triggers once for the damage of two blockers")
            .permanents(P0, &[FIVE])
            .battlefield(P1, &[Prop::Vanilla, Prop::GreenWhiteCreature])
            .actions(&[
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.attacks_with(PUMMELER),
                THEM.chooses(DecisionKind::Blocker, Prop::Vanilla),
                THEM.chooses(DecisionKind::Blocker, Prop::GreenWhiteCreature),
                advance_to(1, TurnStep::DeclareBlockers),
                ME.passes(),
                ME.chooses(DecisionKind::DamageDivision, Prop::GreenWhiteCreature),
                ME.chooses(DecisionKind::DamageDivision, Prop::Vanilla),
                ME.targets_player(THEM),
                ME.has(Zone::Graveyard, PUMMELER, 1),
                stack(1),
                Resolve,
                THEM.life(15),
                stack(0),
            ]),
        Scenario::new("damage to Magma Pummeler without a counter is not prevented")
            .interaction(&[BOLT, Card::GloriousAnthem])
            .permanents(
                P0,
                &[
                    Permanent::new(PUMMELER),
                    Permanent::new(Card::GloriousAnthem),
                    MOUNTAIN,
                ],
            )
            .hand(P0, &[BOLT])
            .actions(&[
                ME.pt(PUMMELER, 1, 1),
                ME.casts(BOLT),
                ME.targets(PUMMELER),
                Resolve,
                ME.has(Zone::Graveyard, PUMMELER, 1),
                stack(0),
            ]),
        // The additional effect of a prevention still happens where the damage can't be prevented
        // (see CR 615.12), so the counters come off beside the damage.
        Scenario::new("Magma Pummeler loses counters to damage that can't be prevented")
            .interaction(&[GIANT])
            .permanents(P0, &[FIVE, MOUNTAIN, MOUNTAIN])
            .hand(P0, &[GIANT])
            .actions(&[
                ME.casts_face(GIANT, FaceIx::BACK),
                ME.targets(PUMMELER),
                Resolve,
                ME.counters(PUMMELER, CounterKind::PlusOne, 3),
                ME.pt(PUMMELER, 3, 3),
                ME.targets_player(THEM),
                Resolve,
                THEM.life(18),
                ME.controls(PUMMELER, 1),
            ]),
        // Its controller chooses which prevention applies (see CR 616.1).
        Scenario::new("Mending Hands can spare the counters of Magma Pummeler")
            .interaction(&[BOLT, MENDING])
            .permanents(P0, &[FIVE, MOUNTAIN, Permanent::new(Card::Plains)])
            .hand(P0, &[BOLT, MENDING])
            .actions(&[
                ME.casts(MENDING),
                ME.targets(PUMMELER),
                Resolve,
                ME.casts(BOLT),
                ME.targets(PUMMELER),
                Resolve,
                ME.picks(MENDING),
                ME.counters(PUMMELER, CounterKind::PlusOne, 5),
                stack(0),
            ]),
        // Both creatures deal their damage at the same time (see CR 701.14a), so Magma Pummeler
        // still has the counters that give it deathtouch.
        Scenario::new("Magma Pummeler loses its counters after both halves of a fight")
            .interaction(&[PREY, Card::BushmasterCoiledHenchman])
            .battlefield(P0, &[Prop::GreenWhiteCreature, Card::Forest])
            .hand(P0, &[PREY])
            .permanents(P1, &[TWO, Permanent::new(Card::BushmasterCoiledHenchman)])
            .actions(&[
                ME.casts(PREY),
                ME.targets(PUMMELER),
                Resolve,
                THEM.has(Zone::Graveyard, PUMMELER, 1),
                ME.has(Zone::Graveyard, Prop::GreenWhiteCreature, 1),
                THEM.targets_player(ME),
                Resolve,
                ME.life(18),
            ]),
    ];
}
