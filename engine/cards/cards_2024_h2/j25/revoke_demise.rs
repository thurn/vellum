// Generated from the card store by `just card header`: notes go below the end marker.
//! Revoke Demise {4}{B}
//! Sorcery
//!
//! This spell costs {2} less to cast if it targets a creature card with mana value 3 or less.
//! Return target creature card from your graveyard to the battlefield. You gain 2 life.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RevokeDemise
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
            SpellCost::Less(2),
        ))
        .on_the_stack(),
        Ability::spell()
            .target(&TargetSpec::one(
                TargetKind::GraveyardCard,
                Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
            ))
            .effect(&sequence(&[
                return_to_battlefield(target()),
                gain_life(you(), 2),
            ])),
    ])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::It)])])
    .card();
