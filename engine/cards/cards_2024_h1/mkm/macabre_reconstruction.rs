// Generated from the card store by `just card header`: notes go below the end marker.
//! Macabre Reconstruction {3}{B}
//! Sorcery
//!
//! This spell costs {2} less to cast if a creature card was put into your graveyard from anywhere
//! this turn.
//! Return up to two target creature cards from your graveyard to your hand.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MacabreReconstruction
    .abilities(&[
        Ability::rule_change(&RuleChange::spell_costs(
            Players::You,
            Filter::Any,
            SpellCost::Less(2),
        ))
        .on_the_stack()
        .only_if(&Condition::Compare(
            Amount::Tally(
                Players::You,
                Tally::ZoneMoves(ZoneMoves::put_into_graveyard(
                    &Filter::All(&[creature(), Filter::Not(&Filter::Token)]),
                    None,
                )),
                Span::ThisTurn,
            ),
            Comparison::AtLeast,
            Amount::Fixed(1),
        )),
        Ability::spell()
            .target(&TargetSpec::up_to(
                2,
                TargetKind::GraveyardCard,
                creature_you_control(),
            ))
            .effect(&return_to_hand(target())),
    ])
    .card();
