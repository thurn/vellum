// Generated from the card store by `just card header`: notes go below the end marker.
//! Battle at the Helvault {4}{W}{W}
//! Enchantment — Saga
//!
//! (As this Saga enters and after your draw step, add a lore counter. Sacrifice after III.)
//! I, II — For each player, exile up to one target non-Saga, nonland permanent that player controls
//! until this Saga leaves the battlefield.
//! III — Create Avacyn, a legendary 8/8 white Angel creature token with flying, vigilance, and
//! indestructible.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Battle at the Helvault
static AVACYN: CardDef = Token::Avacyn
    .keywords(
        Keywords::FLYING
            .union(Keywords::VIGILANCE)
            .union(Keywords::INDESTRUCTIBLE),
    )
    .card();

pub static CARD: CardDef = Printed::BattleAtTheHelvault
    .abilities(&[
        Ability::chapters::<1, 2>()
            .target(
                &TargetSpec::one(
                    TargetKind::Permanent,
                    Filter::All(&[
                        Filter::Not(&Filter::Subtype(Subtype::Saga)),
                        Filter::Not(&Filter::Types(Types::LAND)),
                    ]),
                )
                .for_each_player(),
            )
            .effect(&exile_until_this_leaves(target())),
        Ability::chapter(3).effect(&create_tokens(you(), &AVACYN, 1)),
    ])
    .card()
    .creating(&[&AVACYN]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
