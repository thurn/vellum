// Generated from the card store by `just card header`: notes go below the end marker.
//! Sage of the Beyond {5}{U}{U}
//! Creature — Spirit Giant, 5/5
//!
//! Flying
//! Spells you cast from anywhere other than your hand cost {2} less to cast.
//! Foretell {4}{U} (During your turn, you may pay {2} and exile this card from your hand face down.
//! Cast it on a later turn for its foretell cost.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SageOfTheBeyond
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::rule_change(&RuleChange::spell_costs(
            Players::You,
            Filter::CastFromOutsideHand,
            SpellCost::Less(2),
        )),
        Ability::foretell(),
    ])
    .casting(&[CastingOption::Foretell(mana("{4}{U}"))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const SAGE: &str = Card::SageOfTheBeyond;
    const TWICE: &str = Card::ThinkTwice;

    pub const SCENARIOS: &[Scenario] = &[Scenario::new("A flashback spell costs 2 less")
        .battlefield(P0, &[SAGE, Card::Island])
        .graveyard(P0, &[TWICE])
        .library(P0, &[Card::Island; 3])
        .interaction(&[TWICE])
        .actions(&[
            Action::Cast {
                player: P0,
                card: TWICE,
                face: FaceIx::FRONT,
                costs: Castings::only(0),
            },
            Resolve,
            ME.has_cards(Zone::Hand, 1),
        ])];
}
