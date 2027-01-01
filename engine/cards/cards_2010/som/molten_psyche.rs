// Generated from the card store by `just card header`: notes go below the end marker.
//! Molten Psyche {1}{R}{R}
//! Sorcery
//!
//! Each player shuffles the cards from their hand into their library, then draws that many cards.
//! Metalcraft — If you control three or more artifacts, Molten Psyche deals damage to each opponent
//! equal to the number of cards that player has drawn this turn.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "You control three or more artifacts".
const METALCRAFT: Condition = Condition::Compare(
    Amount::Count(&permanents(Filter::All(&[
        Filter::Types(Types::ARTIFACT),
        yours(),
    ]))),
    Comparison::AtLeast,
    Amount::Fixed(3),
);
pub static CARD: CardDef = Printed::MoltenPsyche
    .abilities(&[Ability::spell().effect(&sequence(&[
        for_each_player(
            Players::EachPlayer,
            &sequence(&[
                shuffle_into(that_player(), hand_of(&Players::ThatPlayer)),
                Effect::Draw {
                    player: that_player(),
                    count: Amount::ThatMany,
                },
            ]),
        ),
        if_then(
            METALCRAFT,
            // One damage event, however many opponents there are.
            &Effect::Damage(DamageInstruction::DealDamageSplit {
                from: this(),
                parts: &[(
                    Recipients::Players(Players::EachOpponent),
                    Amount::CardsDrawn(Players::ThatPlayer),
                )],
            }),
        ),
    ]))])
    .flavor_words(&[FlavorWord::last(0, "Metalcraft")])
    .card();
