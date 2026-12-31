// Generated from the card store by `just card header`: notes go below the end marker.
//! Frostpyre Arcanist {4}{U}
//! Creature — Giant Wizard, 2/5
//!
//! This spell costs {1} less to cast if you control a Giant or a Wizard.
//! When this creature enters, search your library for an instant or sorcery card with the same name
//! as a card in your graveyard, reveal it, put it into your hand, then shuffle.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FrostpyreArcanist
    .abilities(&[
        Ability::rule_change(&RuleChange::spell_costs(
            Players::You,
            Filter::Any,
            SpellCost::Less(1),
        ))
        .on_the_stack()
        .only_if(&Condition::Compare(
            Amount::Count(&Objects::All {
                zone: Zone::Battlefield,
                filter: Filter::All(&[
                    Filter::AnyOf(&[
                        Filter::Subtype(Subtype::Giant),
                        Filter::Subtype(Subtype::Wizard),
                    ]),
                    Filter::Whose(&Players::You),
                ]),
            }),
            Comparison::AtLeast,
            Amount::Fixed(1),
        )),
        when_enters(&search(
            you(),
            Filter::All(&[
                instant_or_sorcery(),
                Filter::SameNameAs(&Objects::All {
                    zone: Zone::Graveyard,
                    filter: Filter::Whose(&Players::You),
                }),
            ]),
            Found::RevealToHand,
        )),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[Scenario::new(
        "frostpyre arcanist fetches nothing with no matching card in the graveyard",
    )
    .interaction(&["Lightning Bolt"])
    .seed(0)
    .at(1, P0, TurnStep::PrecombatMain)
    .battlefield(P0, &["Island"; 5])
    .hand(P0, &["Frostpyre Arcanist"])
    .library(
        P0,
        &[
            "Lightning Bolt",
            "Island",
            "Island",
            "Island",
            "Island",
            "Island",
            "Island",
            "Island",
            "Island",
            "Island",
            "Island",
            "Island",
            "Island",
            "Island",
            "Island",
            "Island",
            "Island",
            "Island",
            "Island",
            "Island",
            "Island",
        ],
    )
    .library(P1, &["Island"; 20])
    .actions(&[
        Action::cast(P0, "Frostpyre Arcanist"),
        Action::AdvanceTo {
            turn: 1,
            step: TurnStep::End,
        },
        Action::assert(Assertion::Count {
            player: P0,
            zone: Zone::Library,
            card: Some("Lightning Bolt"),
            count: 1,
        }),
        Action::assert(Assertion::Count {
            player: P0,
            zone: Zone::Hand,
            card: Some("Lightning Bolt"),
            count: 0,
        }),
    ])];
}
