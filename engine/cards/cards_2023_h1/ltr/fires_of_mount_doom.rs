// Generated from the card store by `just card header`: notes go below the end marker.
//! Fires of Mount Doom {2}{R}
//! Legendary Enchantment
//!
//! When Fires of Mount Doom enters, it deals 2 damage to target creature an opponent controls.
//! Destroy all Equipment attached to that creature.
//! {2}{R}: Exile the top card of your library. You may play that card this turn. When you play a
//! card this way, Fires of Mount Doom deals 2 damage to each player.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FiresOfMountDoom
    .abilities(&[
        Ability::triggered(&Trigger::ENTERS)
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Whose(&Players::EachOpponent),
                ]),
            ))
            .effect(&sequence(&[
                Effect::DealDamage {
                    to: Recipients::Permanents(target()),
                    amount: Amount::Fixed(2),
                },
                destroy(permanents(Filter::All(&[
                    Filter::Subtype(Subtype::Equipment),
                    Filter::AttachedTo(&target()),
                ]))),
            ])),
        Ability::activated(Cost::mana(mana("{2}{R}"))).effect(&sequence(&[
            exile(top_of_library(&Players::You, 1)),
            permit_cast(
                you(),
                those(),
                Duration::EndOfTurn,
                CastTerms::PLAIN.played().worded_this_turn(),
            ),
            delay_with(2, those()),
        ])),
        Ability::triggered(&Trigger::PLAYS_A_CARD_THIS_WAY).effect(&Effect::DealDamage {
            to: Recipients::Players(Players::EachPlayer),
            amount: Amount::Fixed(2),
        }),
    ])
    .card();
