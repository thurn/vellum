// Generated from the card store by `just card header`: notes go below the end marker.
//! Zurzoth, Chaos Rider {2}{R}
//! Legendary Creature — Devil, 2/3
//!
//! Whenever an opponent draws their first card each turn, if it's not their turn, you create a 1/1
//! red Devil creature token with "When this token dies, it deals 1 damage to any target."
//! Whenever one or more Devils you control attack one or more players, you and those players each
//! draw a card, then discard a card at random.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Zurzoth, Chaos Rider
static DEVIL: CardDef = Token::DevilToken
    .abilities(&[Ability::triggered(&Trigger::DIES)
        .target(&TargetSpec::any_target())
        .effect(&deal_damage_to_any_target(1))])
    .card();

pub static CARD: CardDef = Printed::ZurzothChaosRider
    .abilities(&[
        Ability::triggered(&const { Trigger::draws_nth(Players::EachOpponent, 1) })
            .only_if(&Condition::Not(&Condition::TurnOf(Players::ThatPlayer)))
            .effect(&create_tokens(you(), &DEVIL, 1)),
        Ability::triggered(&const { Trigger::attack_players(Filter::Subtype(Subtype::Devil)) })
            .effect(&sequence(&[
                draw(Players::YouAndAttacked, 1),
                discard_at_random(Players::YouAndAttacked, Amount::Fixed(1)),
            ])),
    ])
    .wordings(&[
        Wording::of(0).says_you().refers(&[(0, Reference::It)]),
        Wording::of(1).joined(&[Join::Then]),
    ])
    .card()
    .creating(&[&DEVIL]);
