// Generated from the card store by `just card header`: notes go below the end marker.
//! Sliver Gravemother {W}{U}{B}{R}{G}
//! Legendary Creature — Sliver, 6/6
//!
//! The "legend rule" doesn't apply to Slivers you control.
//! Each Sliver creature card in your graveyard has encore {X}, where X is its mana value.
//! Encore {5} ({5}, Exile this card from your graveyard: For each opponent, create a token copy
//! that attacks that opponent this turn if able. They gain haste. Sacrifice them at the beginning
//! of the next end step. Activate only as a sorcery.)
// End of the generated card header.
// Provisional (proof, oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const SLIVERS_YOU_CONTROL: Objects =
    permanents(Filter::All(&[Filter::Subtype(Subtype::Sliver), yours()]));

pub static CARD: CardDef = Printed::SliverGravemother
    .abilities(&[
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::LegendRule(SLIVERS_YOU_CONTROL),
            when: When::Never,
        }),
        Ability::static_ability(&LayerSpec {
            affected: Objects::Everywhere(Filter::All(&[
                creature(),
                Filter::Subtype(Subtype::Sliver),
                yours(),
                Filter::InZone(Zone::Graveyard),
            ])),
            condition: None,
            modifications: &[Modification::GrantEncoreForManaValue],
        }),
        Ability::encore(
            mana("{5}"),
            &for_each_player(each_opponent(), &sequence(&Ability::encore_steps(3))),
        ),
        Ability::encore_sacrifice(),
    ])
    .card();
