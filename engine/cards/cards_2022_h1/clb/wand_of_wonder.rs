// Generated from the card store by `just card header`: notes go below the end marker.
//! Wand of Wonder {3}{R}
//! Artifact
//!
//! {4}, {T}: Roll a d20. Each opponent exiles cards from the top of their library until they exile
//! an instant or sorcery card, then shuffles the rest into their library. You may cast up to X
//! instant and/or sorcery spells from among cards exiled this way without paying their mana costs.
//! 1—9 | X is one.
//! 10—19 | X is two.
//! 20 | X is three.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// The cards exiled this way that are still exiled are the instant and sorcery cards, because the
/// rest have been shuffled away.
const fn may_cast_up_to(most: u8) -> Effect {
    may_cast_up_to_on(you(), Objects::ExiledThisWay, &TERMS, most)
}

static TERMS: CastTerms = CastTerms::FREE.spells(&instant_or_sorcery());

pub static CARD: CardDef = Printed::WandOfWonder
    .abilities(&[
        Ability::activated(Cost::of(mana("{4}"), &[CostPart::TAP])).effect(&Effect::roll_d_plus(
            20,
            Amount::Fixed(0),
            &[
                for_each_player(
                    each_opponent(),
                    &sequence(&[
                        Effect::ExileUntil {
                            player: that_player(),
                            matching: ExileMatch::Card {
                                filter: instant_or_sorcery(),
                                below: None,
                            },
                            when_found: &Effect::NOTHING,
                        },
                        shuffle_into(
                            that_player(),
                            matching(&those(), Filter::Not(&instant_or_sorcery())),
                        ),
                    ]),
                ),
                Effect::result_table(&[
                    row(1, 9, &[may_cast_up_to(1)]),
                    row(10, 19, &[may_cast_up_to(2)]),
                    row(20, 20, &[may_cast_up_to(3)]),
                ]),
            ],
        )),
    ])
    .card();
