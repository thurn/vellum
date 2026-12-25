// Generated from the card store by `just card header`: notes go below the end marker.
//! Diregraf Rebirth {3}{B}{G}
//! Sorcery
//!
//! This spell costs {1} less to cast for each creature that died this turn.
//! Return target creature card from your graveyard to the battlefield.
//! Flashback {5}{B}{G} (You may cast this card from your graveyard for its flashback cost. Then
//! exile it.)
// End of the generated card header.
// Provisional (unread d45d390d077e, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DiregrafRebirth
    .abilities(&[
        Ability::rule_change(&RuleChange::spell_costs(
            Players::You,
            Filter::Any,
            SpellCost::LessBy(&Amount::Tally(
                Players::EachPlayer,
                Tally::CreaturesDied,
                Span::ThisTurn,
            )),
        ))
        .on_the_stack(),
        Ability::spell()
            .target(&TargetSpec::one(
                TargetKind::GraveyardCard,
                Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
            ))
            .effect(&return_to_battlefield(target())),
    ])
    .casting(&[CastingOption::Flashback {
        cost: mana("{5}{B}{G}"),
        parts: &[],
    }])
    .card();
