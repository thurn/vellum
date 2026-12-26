// Generated from the card store by `just card header`: notes go below the end marker.
//! Polukranos, Unchained {2}{B}{G}
//! Legendary Creature — Zombie Hydra, 0/0
//!
//! Polukranos enters with six +1/+1 counters on it. It escapes with twelve +1/+1 counters on it
//! instead.
//! If damage would be dealt to Polukranos while it has a +1/+1 counter on it, prevent that damage
//! and remove that many +1/+1 counters from it.
//! {1}{B}{G}: Polukranos fights another target creature.
//! Escape—{4}{B}{G}, Exile six other cards from your graveyard.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PolukranosUnchained
    .abilities(&[
        Ability::replacing(&Replacement::enters_with_counters(
            CounterKind::PlusOne,
            &Amount::Fixed(6),
        ))
        .only_if(&Condition::Not(&Condition::Paid(CastingKind::Escape))),
        Ability::replacing(&Replacement::enters_with_counters(
            CounterKind::PlusOne,
            &Amount::Fixed(12),
        ))
        .only_if(&Condition::Paid(CastingKind::Escape)),
        Ability::replacing(&Replacement::prevents_damage_removing_that_many(
            CounterKind::PlusOne,
        )),
        Ability::activated(Cost::mana(mana("{1}{B}{G}")))
            .target(&TargetSpec::creature().other())
            .effect(&fight(this(), target())),
        Ability::escape(),
    ])
    .casting(&[CastingOption::Escape {
        cost: mana("{4}{B}{G}"),
        parts: &[CostPart::exile_other(6, Zone::Graveyard, Filter::Any)],
    }])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const POLUKRANOS: &str = Card::PolukranosUnchained;
    const SIX: Permanent = Permanent::new(POLUKRANOS).counters(CounterKind::PlusOne, 6);
    const LANDS: &[&str] = &[Card::Swamp, Card::Forest, Card::Forest];

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("Polukranos, Unchained enters with six counters when cast from the hand")
            .battlefield(P0, &[Card::Swamp, Card::Forest, Card::Forest, Card::Forest])
            .hand(P0, &[POLUKRANOS])
            .actions(&[
                ME.casts(POLUKRANOS),
                Resolve,
                ME.counters(POLUKRANOS, CounterKind::PlusOne, 6),
                ME.pt(POLUKRANOS, 6, 6),
            ]),
        Scenario::new("Polukranos, Unchained escapes with twelve counters and not eighteen")
            .battlefield(
                P0,
                &[
                    Card::Swamp,
                    Card::Forest,
                    Card::Forest,
                    Card::Forest,
                    Card::Forest,
                    Card::Forest,
                ],
            )
            .graveyard(
                P0,
                &[
                    POLUKRANOS,
                    Card::Swamp,
                    Card::Swamp,
                    Card::Swamp,
                    Card::Swamp,
                    Card::Swamp,
                    Card::Swamp,
                ],
            )
            .actions(&[
                Action::Cast {
                    player: P0,
                    card: POLUKRANOS,
                    face: FaceIx::FRONT,
                    costs: Castings::only(0),
                },
                Resolve,
                ME.counters(POLUKRANOS, CounterKind::PlusOne, 12),
                ME.has_cards(Zone::Graveyard, 0),
            ]),
        // The 3/1 deals 3 damage in the fight: none of it is marked, and three counters come off.
        Scenario::new("Polukranos, Unchained loses a counter for each damage a fight deals it")
            .battlefield(P0, LANDS)
            .permanents(P0, &[SIX])
            .battlefield(P1, &[Prop::Flier])
            .actions(&[
                ME.activates(POLUKRANOS, 3),
                Resolve,
                THEM.has(Zone::Graveyard, Prop::Flier, 1),
                ME.counters(POLUKRANOS, CounterKind::PlusOne, 3),
                ME.pt(POLUKRANOS, 3, 3),
            ]),
        // All 3 damage is prevented, but both counters are gone, so it has 0 toughness.
        Scenario::new("Polukranos, Unchained dies to more damage than it has counters")
            .battlefield(P0, LANDS)
            .permanents(
                P0,
                &[Permanent::new(POLUKRANOS).counters(CounterKind::PlusOne, 2)],
            )
            .battlefield(P1, &[Prop::Flier])
            .actions(&[
                ME.activates(POLUKRANOS, 3),
                Resolve,
                ME.has(Zone::Graveyard, POLUKRANOS, 1),
                THEM.has(Zone::Graveyard, Prop::Flier, 1),
            ]),
    ];
}
