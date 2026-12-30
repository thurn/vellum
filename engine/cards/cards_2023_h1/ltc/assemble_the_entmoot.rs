// Generated from the card store by `just card header`: notes go below the end marker.
//! Assemble the Entmoot {3}{G}
//! Enchantment
//!
//! Creatures you control have reach.
//! Sacrifice this enchantment: Create three tapped X/X green Treefolk creature tokens, where X is
//! the amount of life you gained this turn. Put a reach counter on each of them.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static TREEFOLK: CardDef = Token::TreefolkToken
    .abilities(&[Ability::sized_by_x()])
    .card();
static THREE_TREEFOLK: SizedTokens = SizedTokens {
    player: Players::You,
    token: &TREEFOLK,
    count: Amount::Fixed(3),
    size: Amount::Tally(Players::You, Tally::LifeGained, Span::ThisTurn),
};

pub static CARD: CardDef = Printed::AssembleTheEntmoot
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: permanents(creature_you_control()),
            condition: None,
            modifications: &[Modification::AddKeywords(Keywords::REACH)],
        }),
        Ability::activated(Cost::of_parts(&[CostPart::SACRIFICE])).effect(&sequence(&[
            Effect::Bring(Bring::SizedTokensArriving(
                &THREE_TREEFOLK,
                &Arrival::TAPPED,
            )),
            add_counters(those(), CounterKind::Reach, 1),
        ])),
    ])
    .card()
    .creating(&[&TREEFOLK]);
