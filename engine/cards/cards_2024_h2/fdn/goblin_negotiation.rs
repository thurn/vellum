// Generated from the card store by `just card header`: notes go below the end marker.
//! Goblin Negotiation {X}{R}{R}
//! Sorcery
//!
//! Goblin Negotiation deals X damage to target creature. Create a number of 1/1 red Goblin creature
//! tokens equal to the amount of excess damage dealt to that creature this way.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static GOBLIN: CardDef = Token::GoblinToken.card();

pub static CARD: CardDef = Printed::GoblinNegotiation
    .abilities(&[Ability::spell()
        .target(&TargetSpec::creature())
        .effect(&sequence(&[
            Effect::DealDamage {
                to: Recipients::Permanents(target()),
                amount: Amount::X,
            },
            create_tokens_arriving(
                you(),
                &GOBLIN,
                Amount::ExcessDamage(target()),
                Arrival::NONE,
            ),
        ]))])
    .card()
    .creating(&[&GOBLIN]);
