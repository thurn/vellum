// Generated from the card store by `just card header`: notes go below the end marker.
//! Right of Vengeance {3}{W}
//! Instant
//!
//! Until end of turn, whenever a creature deals combat damage to you, destroy that creature and
//! create a 2/1 red Klingon Warrior creature token with haste.
// End of the generated card header.
// Provisional (proof, no-oracle, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Right of Vengeance
use vellum_card::{Dealing, DealtTo, Subject};
static KLINGON_WARRIOR: CardDef = Token::KlingonWarriorToken.keywords(Keywords::HASTE).card();

pub static CARD: CardDef = Printed::RightOfVengeance
    .abilities(&[
        Ability::spell().effect(&grant_trigger(1)),
        Ability::triggered(
            &Trigger::deals_damage(
                Subject::A(Filter::Types(Types::CREATURE)),
                Dealing::Combat,
                DealtTo::Player,
            )
            .whose(Players::You)
            .until(Duration::EndOfTurn),
        )
        .effect(&sequence(&[
            destroy(that_card()),
            create_tokens(you(), &KLINGON_WARRIOR, 1),
        ])),
    ])
    .card()
    .creating(&[&KLINGON_WARRIOR]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const CARD_NAME: &str = Card::RightOfVengeance;
    pub const SCENARIOS: &[Scenario] = &[Scenario::new(
        "Each creature that damages you is destroyed and you get a Klingon Warrior",
    )
    .hand(P1, &[CARD_NAME])
    .battlefield(
        P1,
        &[Card::Plains, Card::Plains, Card::Plains, Card::Plains],
    )
    .battlefield(P0, &[Prop::Vanilla])
    .actions(&[
        THEM.casts(CARD_NAME),
        ME.attacks_with(Prop::Vanilla),
        advance_to(1, TurnStep::CombatDamage),
        Resolve,
        ME.controls(Prop::Vanilla, 0),
        THEM.controls(Token::KlingonWarriorToken.name, 1),
    ])];
}
