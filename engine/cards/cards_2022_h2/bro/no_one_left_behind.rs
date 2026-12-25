// Generated from the card store by `just card header`: notes go below the end marker.
//! No One Left Behind {4}{B}
//! Sorcery
//!
//! This spell costs {3} less to cast if it targets a creature card with mana value 3 or less.
//! Return target creature card from your graveyard to the battlefield.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::NoOneLeftBehind
    .abilities(&[
        Ability::rule_change(&RuleChange::spell_costs(
            Players::You,
            Filter::Targets {
                what: &Recipients::Permanents(Objects::All {
                    zone: Zone::Graveyard,
                    filter: Filter::All(&[Filter::Types(Types::CREATURE), mana_value_at_most(3)]),
                }),
                only: false,
            },
            SpellCost::Less(3),
        ))
        .on_the_stack(),
        Ability::spell()
            .target(&TargetSpec::one(
                TargetKind::GraveyardCard,
                Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
            ))
            .effect(&return_to_battlefield(target())),
    ])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::It)])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const SPELL: &str = Card::NoOneLeftBehind;
    /// Mana value 2.
    const BEARS: &str = Card::GrizzlyBears;
    /// Mana value 5.
    const SERRA: &str = Card::SerraAngel;
    const SWAMP: &str = Card::Swamp;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("returning a small creature card costs {3} less")
            .battlefield(P0, &[SWAMP, SWAMP])
            .graveyard(P0, &[BEARS])
            .hand(P0, &[SPELL])
            .actions(&[
                ME.casts(SPELL),
                Resolve,
                ME.controls(BEARS, 1),
                ME.tapped(SWAMP, 2),
            ]),
        Scenario::new("returning a larger creature card costs the full {4}{B}")
            .battlefield(P0, &[SWAMP, SWAMP, SWAMP, SWAMP, SWAMP])
            .graveyard(P0, &[SERRA])
            .hand(P0, &[SPELL])
            .actions(&[
                ME.casts(SPELL),
                Resolve,
                ME.controls(SERRA, 1),
                ME.tapped(SWAMP, 5),
            ]),
    ];
}
