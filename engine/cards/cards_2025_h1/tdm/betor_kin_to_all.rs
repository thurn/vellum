// Generated from the card store by `just card header`: notes go below the end marker.
//! Betor, Kin to All {2}{W}{B}{G}
//! Legendary Creature — Spirit Dragon, 5/7
//!
//! Flying
//! At the beginning of your end step, if creatures you control have total toughness 10 or greater,
//! draw a card. Then if creatures you control have total toughness 20 or greater, untap each
//! creature you control. Then if creatures you control have total toughness 40 or greater, each
//! opponent loses half their life, rounded up.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const fn total_toughness_at_least(n: u8) -> Condition {
    Condition::Compare(
        Amount::Toughness(permanents(creature_you_control())),
        Comparison::AtLeast,
        Amount::Fixed(n),
    )
}

pub static CARD: CardDef = Printed::BetorKinToAll
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::End, Players::You))
            .only_if(&total_toughness_at_least(10))
            .effect(&sequence(&[
                draw(you(), 1),
                if_then(
                    total_toughness_at_least(20),
                    &Effect::Untap(permanents(creature_you_control())),
                ),
                if_then(
                    total_toughness_at_least(40),
                    &for_each_player(
                        Players::EachOpponent,
                        &Effect::LoseLife {
                            player: that_player(),
                            amount: Amount::Half {
                                of: &Amount::Life(that_player()),
                                round_up: true,
                            },
                        },
                    ),
                ),
            ])),
    ])
    .card();
