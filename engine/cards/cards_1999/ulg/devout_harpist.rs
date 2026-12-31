// Generated from the card store by `just card header`: notes go below the end marker.
//! Devout Harpist {W}
//! Creature — Human, 1/1
//!
//! {T}: Destroy target Aura attached to a creature.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "A creature", as the Aura's host.
const CREATURES: Objects = permanents(creature());

pub static CARD: CardDef = Printed::DevoutHarpist
    .abilities(&[Ability::activated(Cost::TAP)
        .target(&TargetSpec::permanent(Filter::All(&[
            Filter::Subtype(Subtype::Aura),
            Filter::AttachedTo(&CREATURES),
        ])))
        .effect(&destroy(target()))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const HARPIST: &str = Card::DevoutHarpist;
    const STRENGTH: &str = Card::HolyStrength;
    const GROWTH: &str = Card::WildGrowth;

    const fn harpist_offered(available: bool) -> Action {
        Action::assert(Assertion::ActivationAvailable {
            player: P0,
            card: HARPIST,
            available,
        })
    }

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("Devout Harpist destroys an Aura on a creature, not one on a land")
                .interaction(&[GROWTH, STRENGTH])
                .battlefield(P0, &[HARPIST, Card::Plains, Card::Forest])
                .hand(P0, &[STRENGTH, GROWTH])
                .actions(&[
                    ME.casts(GROWTH),
                    ME.targets(Card::Forest),
                    Resolve,
                    harpist_offered(false),
                    ME.casts(STRENGTH),
                    Resolve,
                    harpist_offered(true),
                    ME.activates(HARPIST, 0),
                    Resolve,
                    ME.has(Zone::Graveyard, STRENGTH, 1),
                    ME.controls(GROWTH, 1),
                ]),
        ];
}
