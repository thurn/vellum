// Generated from the card store by `just card header`: notes go below the end marker.
//! Lullmage's Domination {X}{U}{U}{U}
//! Sorcery
//!
//! This spell costs {3} less to cast if it targets a creature whose controller has eight or more
//! cards in their graveyard.
//! Gain control of target creature with mana value X.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::LullmagesDomination
    .abilities(&[
        Ability::rule_change(&RuleChange::spell_costs(
            Players::You,
            Filter::Targets {
                what: &Recipients::Permanents(Objects::All {
                    zone: Zone::Battlefield,
                    filter: Filter::Types(Types::CREATURE),
                }),
                only: false,
            },
            SpellCost::LessIfTargetController {
                amount: 3,
                condition: &Condition::Compare(
                    Amount::Count(&Objects::Other(&graveyard_of(&Players::You))),
                    Comparison::AtLeast,
                    Amount::Fixed(8),
                ),
            },
        ))
        .on_the_stack(),
        Ability::spell()
            .target(&TargetSpec::permanent(Filter::All(&[
                creature(),
                mana_value_is_x(),
            ])))
            .effect(&modify(
                target(),
                &[Modification::Control],
                Duration::Indefinite,
            )),
    ])
    .card();
