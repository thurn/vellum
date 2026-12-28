// Generated from the card store by `just card header`: notes go below the end marker.
//! Võx, Child of the Collective {4}{U}
//! Legendary Artifact Creature — Borg, 3/3
//!
//! When Võx enters and at the beginning of your first main phase, the next artifact creature spell
//! and the next Spacecraft spell you cast this turn have undaunted. (They cost {1} less to cast for
//! each opponent.)
// End of the generated card header.
// Provisional (proof, no-oracle, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "The next artifact creature spell and the next Spacecraft spell you cast this turn have
/// undaunted." Each waits for its own spell, and an artifact creature that is a Spacecraft is both.
static UNDAUNTED: Effect = sequence(&[
    change_rule(
        &RuleChange::spell_costs(
            Players::You,
            Filter::All(&[
                Filter::Types(Types::ARTIFACT),
                Filter::Types(Types::CREATURE),
            ]),
            SpellCost::NextUndaunted,
        ),
        Duration::EndOfTurn,
    ),
    change_rule(
        &RuleChange::spell_costs(
            Players::You,
            Filter::Subtype(Subtype::Spacecraft),
            SpellCost::NextUndaunted,
        ),
        Duration::EndOfTurn,
    ),
]);

pub static CARD: CardDef = Printed::VoxChildOfTheCollective
    .abilities(&[
        Ability::triggered(&Trigger::ENTERS).effect(&UNDAUNTED),
        Ability::triggered(&Trigger::step(TurnStep::PrecombatMain, Players::You))
            .effect(&UNDAUNTED)
            .in_paragraph_before(),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const VOX: &str = Card::VoxChildOfTheCollective;
    const ISLAND: &str = Card::Island;
    const GOLEM: &str = Card::StoneGolem;
    const SLIVER: &str = Card::MetallicSliver;
    const DAWNSIRE: &str = Card::DawnsireSunstarDreadnought;

    pub const SCENARIOS: &[Scenario] = &[
        // With two opponents each of the two spells costs {2} less, and the next artifact creature
        // spell after them costs what it says.
        Scenario::new("Võx gives the next artifact creature and the next Spacecraft undaunted")
            .interaction(&[GOLEM, DAWNSIRE, SLIVER])
            .seats(3)
            .at(1, P0, TurnStep::Upkeep)
            .battlefield(
                P0,
                &[VOX, ISLAND, ISLAND, ISLAND, ISLAND, ISLAND, ISLAND, ISLAND],
            )
            .hand(P0, &[GOLEM, DAWNSIRE, SLIVER])
            .actions(&[
                advance_to(1, TurnStep::PrecombatMain),
                Resolve,
                ME.casts(GOLEM),
                ME.tapped(ISLAND, 3),
                Resolve,
                ME.casts(SLIVER),
                ME.tapped(ISLAND, 4),
                Resolve,
                ME.casts(DAWNSIRE),
                ME.tapped(ISLAND, 7),
            ]),
        Scenario::new("Võx gives undaunted as it enters")
            .interaction(&[GOLEM])
            .seats(3)
            .battlefield(
                P0,
                &[
                    ISLAND, ISLAND, ISLAND, ISLAND, ISLAND, ISLAND, ISLAND, ISLAND,
                ],
            )
            .hand(P0, &[VOX, GOLEM])
            .actions(&[
                ME.casts(VOX),
                Resolve,
                Resolve,
                ME.casts(GOLEM),
                ME.tapped(ISLAND, 8),
            ]),
    ];
}
