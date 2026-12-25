// Generated from the card store by `just card header`: notes go below the end marker.
//! Mishra's Command {X}{R}
//! Sorcery
//!
//! Choose two —
//! • Choose target player. They may discard up to X cards. Then they draw a card for each card
//! discarded this way.
//! • This spell deals X damage to target creature.
//! • This spell deals X damage to target planeswalker.
//! • Target creature gets +X/+0 and gains haste until end of turn.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MishrasCommand
    .abilities(&[Ability::modal(&Modal::choose(
        ModeCount::exactly(2),
        &[
            Mode::new(
                &sequence(&[
                    Effect::DiscardUpTo {
                        player: target_player(),
                        count: Amount::X,
                    },
                    Effect::Draw {
                        player: target_player(),
                        count: Amount::ThatMany,
                    },
                ]),
                &[TargetSpec::player()],
            ),
            Mode::new(
                &Effect::DealDamage {
                    to: Recipients::Permanents(target()),
                    amount: Amount::X,
                },
                &[TargetSpec::creature()],
            ),
            Mode::new(
                &Effect::DealDamage {
                    to: Recipients::Permanents(target()),
                    amount: Amount::X,
                },
                &[TargetSpec::permanent(Filter::Types(Types::PLANESWALKER))],
            ),
            Mode::new(
                &modify(
                    target(),
                    &[
                        Modification::ModifyPtBy {
                            power: &Amount::X,
                            toughness: &Amount::Fixed(0),
                            signs: PtSigns::Plus,
                        },
                        Modification::AddKeywords(Keywords::HASTE),
                    ],
                    Duration::EndOfTurn,
                ),
                &[TargetSpec::creature()],
            ),
        ],
    ))])
    .card();
