// Generated from the card store by `just card header`: notes go below the end marker.
//! Mycosynth Lattice {6}
//! Artifact
//!
//! All permanents are artifacts in addition to their other types.
//! All cards that aren't on the battlefield, spells, and permanents are colorless.
//! Players may spend mana as though it were mana of any color.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MycosynthLattice
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: permanents(Filter::All(&[])),
            condition: None,
            modifications: &[Modification::AddTypes(Types::ARTIFACT)],
        }),
        Ability::static_ability(&LayerSpec {
            affected: Objects::Everywhere(Filter::Any),
            condition: None,
            modifications: &[Modification::SetColors(Colors::NONE)],
        }),
        Ability::rule_change(&RuleChange {
            players: Players::EachPlayer,
            what: Governed::SpendAsAnyColorForAnything,
            when: When::AsUsual,
        }),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[
        // The opponent of the Lattice's controller casts a green and white creature with Mountains.
        Scenario::new("every player spends mana as any color under Mycosynth Lattice")
            .battlefield(P0, &[Card::MycosynthLattice])
            .battlefield(P1, &[Card::Mountain, Card::Mountain])
            .hand(P1, &[Prop::GreenWhiteCreature])
            .actions(&[
                advance_to(2, TurnStep::PrecombatMain),
                THEM.casts(Prop::GreenWhiteCreature),
                Resolve,
                THEM.controls(Prop::GreenWhiteCreature, 1),
            ]),
        Scenario::new("the controller of Mycosynth Lattice spends mana as any color")
            .battlefield(
                P0,
                &[Card::MycosynthLattice, Card::Mountain, Card::Mountain],
            )
            .hand(P0, &[Prop::GreenWhiteCreature])
            .actions(&[
                ME.casts(Prop::GreenWhiteCreature),
                Resolve,
                ME.controls(Prop::GreenWhiteCreature, 1),
            ]),
    ];
}
