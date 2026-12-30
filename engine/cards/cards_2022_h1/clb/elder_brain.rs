// Generated from the card store by `just card header`: notes go below the end marker.
//! Elder Brain {5}{B}{B}
//! Creature — Horror, 6/6
//!
//! Menace
//! Whenever this creature attacks a player, exile all cards from that player's hand, then they draw
//! that many cards. You may play lands and cast spells from among the exiled cards for as long as
//! they remain exiled. If you cast a spell this way, you may spend mana as though it were mana of
//! any color to cast it.
// End of the generated card header.
// Provisional (proof, oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
pub static CARD: CardDef = Printed::ElderBrain
    .keywords(Keywords::MENACE)
    .abilities(&[
        Ability::triggered(&Trigger::ATTACKS.attacking(Players::EachOpponent)).effect(&sequence(
            &[
                exile(hand_of(&that_player())),
                Effect::Draw {
                    player: that_player(),
                    count: Amount::ThatMany,
                },
                permit_cast(
                    you(),
                    Objects::ExiledThisWay,
                    Duration::Indefinite,
                    CastTerms::PLAIN.played().any_color(),
                ),
            ],
        )),
    ])
    .card();
