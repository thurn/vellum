// Generated from the card store by `just card header`: notes go below the end marker.
//! Kroxa, Titan of Death's Hunger {B}{R}
//! Legendary Creature — Elder Giant, 6/6
//!
//! When Kroxa enters, sacrifice it unless it escaped.
//! Whenever Kroxa enters or attacks, each opponent discards a card, then each opponent who didn't
//! discard a nonland card this way loses 3 life.
//! Escape—{B}{B}{R}{R}, Exile five other cards from your graveyard. (You may cast this card from
//! your graveyard for its escape cost.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const EFFECT: Effect = sequence(&[
    discard(each_opponent(), 1),
    lose_life(
        Players::DidntDiscard(&Filter::Not(&Filter::Types(Types::LAND))),
        3,
    ),
]);

pub static CARD: CardDef = Printed::KroxaTitanOfDeathsHunger
    .abilities(&[
        when_enters(&if_then(
            Condition::Not(&Condition::Paid(CastingKind::Escape)),
            &sacrifice(this()),
        )),
        when_enters(&EFFECT),
        whenever_attacks(&EFFECT).in_paragraph_before(),
        Ability::escape(),
    ])
    .casting(&[CastingOption::Escape {
        cost: mana("{B}{B}{R}{R}"),
        parts: &[CostPart::exile_other(5, Zone::Graveyard, Filter::Any)],
    }])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const KROXA: &str = Card::KroxaTitanOfDeathsHunger;

    pub const SCENARIOS: &[Scenario] = &[Scenario::new(
        "A discard that puts Obstinate Baloth onto the battlefield is a nonland discard",
    )
    .interaction(&[Card::ObstinateBaloth])
    .hand(P0, &[KROXA])
    .battlefield(P0, &[Card::Swamp, Card::Mountain])
    .hand(P1, &[Card::ObstinateBaloth])
    .actions(&[
        ME.casts(KROXA),
        Resolve,
        Action::order_trigger(P0, KROXA, 0),
        Resolve,
        Resolve,
        THEM.controls(Card::ObstinateBaloth, 1),
        THEM.life(24),
    ])];
}
