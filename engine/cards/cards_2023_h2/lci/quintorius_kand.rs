// Generated from the card store by `just card header`: notes go below the end marker.
//! Quintorius Kand {3}{R}{W}
//! Legendary Planeswalker — Quintorius, loyalty 4
//!
//! Whenever you cast a spell from exile, Quintorius Kand deals 2 damage to each opponent and you
//! gain 2 life.
//! +1: Create a 3/2 red and white Spirit creature token.
//! −3: Discover 4.
//! −6: Exile any number of target cards from your graveyard. Add {R} for each card exiled this way.
//! You may play those cards this turn.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

// Token printings as made by: Quintorius Kand
static SPIRIT: CardDef = Token::SpiritToken.card();
const DISCOVER: Effect = discover!(Amount::Fixed(4));

pub static CARD: CardDef = Printed::QuintoriusKand
    .abilities(&[
        Ability::triggered(&const { Trigger::casts_from(Players::You, Filter::Any, Zone::Exile) })
            .effect(&sequence(&[
                Effect::DealDamage {
                    to: Recipients::Players(each_opponent()),
                    amount: Amount::Fixed(2),
                },
                gain_life(you(), 2),
            ])),
        Ability::activated(Cost::loyalty(1)).effect(&create_tokens(you(), &SPIRIT, 1)),
        Ability::activated(Cost::loyalty(-3)).effect(&DISCOVER),
        Ability::activated(Cost::loyalty(-6))
            .target(&TargetSpec::graveyard_card(Filter::Whose(&Players::You)).range(0, u8::MAX))
            .effect(&sequence(&[
                exile(target()),
                add_mana_of_kind(you(), ManaColor::Red, Amount::Count(&those())),
                permit_cast(
                    you(),
                    those(),
                    Duration::EndOfTurn,
                    CastTerms::PLAIN.played().worded_this_turn(),
                ),
            ])),
    ])
    .wordings(&[Wording::of(0).joined(&[Join::And])])
    .card()
    .creating(&[&SPIRIT]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
