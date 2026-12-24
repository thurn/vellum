// Generated from the card store by `just card header`: notes go below the end marker.
//! Charred Foyer {3}{R}
//! Enchantment — Room
//!
//! At the beginning of your upkeep, exile the top card of your library. You may play it this turn.
//! (You may cast either half. That door unlocks on the battlefield. As a sorcery, you may pay the
//! mana cost of a locked door to unlock it.)
//!
//! Warped Space {4}{R}{R}
//! Enchantment — Room
//!
//! Once each turn, you may pay {0} rather than pay the mana cost for a spell you cast from exile.
//! (You may cast either half. That door unlocks on the battlefield. As a sorcery, you may pay the
//! mana cost of a locked door to unlock it.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = room(&doors(
    Card::CharredFoyerWarpedSpace,
    &halves(
        Printed::CharredFoyer.abilities(&[Ability::triggered(&Trigger::step(
            TurnStep::Upkeep,
            Players::You,
        ))
        .effect(&sequence(&[
            exile(top_of_library(&you(), 1)),
            permit_cast(
                you(),
                those(),
                Duration::EndOfTurn,
                CastTerms::PLAIN.played().worded_this_turn(),
            ),
        ]))]),
        Printed::WarpedSpace.abilities(&[Ability::rule_change(
            &RuleChange::pay_instead_once_each_turn(Filter::Any, Zone::Exile, mana("{0}")),
        )]),
    ),
));
