// Generated from the card store by `just card header`: notes go below the end marker.
//! You've Been Caught Stealing {1}{R}
//! Sorcery
//!
//! Choose one —
//! • Threaten the Merchant — Each creature blocks this turn if able.
//! • Bribe the Guards — You create a Treasure token for each opponent who was dealt damage this
//! turn. (It's an artifact with "{T}, Sacrifice this token: Add one mana of any color.")
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use crate::tokens::TREASURE;

/// "Each creature blocks this turn if able."
static ALL_BLOCK: RuleChange = RuleChange {
    players: Players::You,
    what: Governed::BlocksAnyIfAble(permanents(Filter::Types(Types::CREATURE))),
    when: When::AsUsual,
};

pub static CARD: CardDef = Printed::YouveBeenCaughtStealing
    .abilities(&[Ability::modal(&Modal::choose_one(&[
        Mode::new(&change_rule(&ALL_BLOCK, Duration::EndOfTurn), &[])
            .costed(ManaCost::NONE, Some("Threaten the Merchant")),
        Mode::new(
            &create_tokens_arriving(
                you(),
                &TREASURE,
                Amount::PlayersWho(
                    Players::EachOpponent,
                    &Condition::Compare(
                        Amount::Tally(Players::You, Tally::DealtDamage, Span::ThisTurn),
                        Comparison::AtLeast,
                        Amount::Fixed(1),
                    ),
                ),
                Arrival::NONE,
            ),
            &[],
        )
        .costed(ManaCost::NONE, Some("Bribe the Guards")),
    ]))])
    .card()
    .creating(&[&TREASURE]);
