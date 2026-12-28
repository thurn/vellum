// Generated from the card store by `just card header`: notes go below the end marker.
//! Chain of Vapor {U}
//! Instant
//!
//! Return target nonland permanent to its owner's hand. Then that permanent's controller may
//! sacrifice a land of their choice. If the player does, they may copy this spell and may choose a
//! new target for that copy.
// End of the generated card header.
// Provisional (no-oracle, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ChainOfVapor
    .abilities(&[Ability::spell()
        .target(&TargetSpec::permanent(nonland()))
        .effect(&sequence(&[
            return_to_hand(target()),
            may_pay_cost(
                its_controller(),
                Cost::part(&CostPart::sacrifice(Filter::Types(Types::LAND))),
            ),
            if_then(
                Condition::Did,
                &may(
                    its_controller(),
                    &copy_spell_for(its_controller(), Objects::This),
                ),
            ),
        ]))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[Scenario::new(
        "Chain of Vapor lets the bounced permanent's controller trade a land for a copy",
    )
    .interaction(&[Card::LlanowarElves])
    .hand(P0, &[Card::ChainOfVapor])
    .battlefield(P0, &[Card::Island, Card::LlanowarElves])
    .battlefield(P1, &[Card::Forest, Card::GrizzlyBears])
    .library(P0, &[Card::Island, Card::Island])
    .library(P1, &[Card::Forest, Card::Forest])
    .actions(&[
        ME.casts(Card::ChainOfVapor),
        ME.targets(Card::GrizzlyBears),
        Resolve,
        THEM.picks_up_to(Card::Forest),
        THEM.yes(),
        THEM.targets(Card::LlanowarElves),
        Resolve,
        ME.done_picking(),
        THEM.has(Zone::Hand, Card::GrizzlyBears, 1),
        THEM.has(Zone::Graveyard, Card::Forest, 1),
        ME.has(Zone::Hand, Card::LlanowarElves, 1),
    ])];
}
