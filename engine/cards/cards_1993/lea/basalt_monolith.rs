// Generated from the card store by `just card header`: notes go below the end marker.
//! Basalt Monolith {3}
//! Artifact
//!
//! This artifact doesn't untap during your untap step.
//! {T}: Add {C}{C}{C}.
//! {3}: Untap this artifact.
// End of the generated card header.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BasaltMonolith
    .abilities(&[
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::UntapInUntapStep(Objects::This),
            when: When::Never,
        }),
        Ability::tap_for_mana(ManaSet::of(ManaColor::Colorless, 3)),
        Ability::activated(Cost::mana(mana("{3}"))).effect(&Effect::Untap(this())),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const MONOLITH: &str = Card::BasaltMonolith;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("Basalt Monolith's own mana pays to untap it")
            .battlefield(P0, &[MONOLITH])
            .actions(&[
                ME.activates(MONOLITH, 2),
                ME.tapped(MONOLITH, 1),
                Resolve,
                ME.tapped(MONOLITH, 0),
            ]),
        Scenario::new("Three lands untap a tapped Basalt Monolith")
            .permanents(P0, &[Permanent::new(MONOLITH).tapped()])
            .battlefield(P0, &[Card::Island; 3])
            .actions(&[
                ME.activates(MONOLITH, 2),
                Resolve,
                ME.tapped(MONOLITH, 0),
                ME.tapped(Card::Island, 3),
            ]),
    ];
}
