// Generated from the card store by `just card header`: notes go below the end marker.
//! Flash Foliage {2}{G}
//! Instant
//!
//! Cast this spell only during combat after blockers are declared.
//! Create a 1/1 green Saproling creature token that's blocking target creature attacking you.
//! Draw a card.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

// Token printings as made by: Flash Foliage
static SAPROLING: CardDef = Token::SaprolingToken.card();

pub static CARD: CardDef = Printed::FlashFoliage
    .cast_only_if(&Condition::All(&[
        Condition::During {
            turn: None,
            point: TurnPoint::Phase(TurnPhase::Combat),
        },
        Condition::Not(&Condition::During {
            turn: None,
            point: TurnPoint::BeforeStep(TurnStep::DeclareBlockers),
        }),
    ]))
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::AttackingPlayer(&Players::You),
            ]),
        ))
        .effect(&sequence(&[
            create_tokens_blocking(you(), &SAPROLING, Amount::Fixed(1), target()),
            draw(you(), 1),
        ]))])
    .card()
    .creating(&[&SAPROLING]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    /// The token blocks a creature that nothing blocked, which is then a blocked creature and deals
    /// no combat damage to the player it attacked.
    pub const SCENARIOS: &[Scenario] = &[Scenario::new(
        "Flash Foliage's Saproling blocks an unblocked attacker, which deals its player no damage",
    )
    .battlefield(P0, &[Prop::Vanilla])
    .battlefield(P1, &[Card::Forest, Card::Forest, Card::Forest])
    .hand(P1, &[Card::FlashFoliage])
    .library(P1, &[Card::Island])
    .actions(&[
        advance_to(1, TurnStep::BeginningOfCombat),
        ME.passes(),
        ME.attacks_with(Prop::Vanilla),
        advance_to(1, TurnStep::DeclareBlockers),
        ME.passes(),
        THEM.casts(Card::FlashFoliage),
        advance_to(1, TurnStep::EndOfCombat),
        THEM.life(20),
        THEM.has_cards(Zone::Hand, 1),
    ])];
}
