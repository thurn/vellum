// Generated from the card store by `just card header`: notes go below the end marker.
//! _____ Balls of Fire {3}{R}
//! Enchantment
//!
//! When this enchantment enters, you may put a name sticker on it.
//! Whenever you put a sticker on this enchantment, it deals damage equal to the number of o's in
//! name stickers on this enchantment to any target.
// End of the generated card header.
// Provisional (proof, oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::SpecIx;

const LETTERS_O: Amount = Amount::NameStickers {
    on: Some(&this()),
    metric: NameMetric::Letter(b'O'),
};

pub static CARD: CardDef = Printed::BallsOfFire
    .abilities(&[
        when_enters(&may_put_sticker_of(StickerKind::Name, this())),
        Ability::triggered(&Trigger::STICKERED)
            .target(&TargetSpec::any_target())
            .effect(&Effect::DealDamage {
                to: Recipients::target(SpecIx::new(0)),
                amount: LETTERS_O,
            }),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    /// "Wrinkly", "Monkey" and "Shenanigans", then "Unassuming", "Gelatinous" and "Serpent", then
    /// "Sassy", "Gremlin" and "Blood".
    const WORDS: &[SheetId] = &[SheetId::new(31), SheetId::new(36), SheetId::new(34)];

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("Blood has two o's, and a later art sticker deals that damage again")
            .interaction(&[Card::Ticketomaton])
            .hand(
                P0,
                &[
                    Card::BallsOfFire,
                    Card::Ticketomaton,
                    Prop::ColorlessCreature,
                ],
            )
            .battlefield(
                P0,
                &[
                    Card::Mountain,
                    Card::Mountain,
                    Card::Mountain,
                    Card::Mountain,
                    Card::Mountain,
                    Card::Mountain,
                    Card::Mountain,
                ],
            )
            .sticker_sheets(P0, WORDS)
            .actions(&[
                ME.casts(Card::BallsOfFire),
                Resolve,
                Resolve,
                ME.puts_sticker(2, 2),
                ME.puts_words_after(0),
                ME.targets_player(THEM),
                Resolve,
                THEM.life(18),
                ME.casts(Card::Ticketomaton),
                Resolve,
                Resolve,
                ME.picks_up_to(Card::BallsOfFire),
                ME.puts_sticker(0, 3),
                ME.targets_player(THEM),
                Resolve,
                THEM.life(16),
            ]),
        Scenario::new("a declined sticker deals no damage")
            .hand(P0, &[Card::BallsOfFire, Prop::ColorlessCreature])
            .battlefield(
                P0,
                &[
                    Card::Mountain,
                    Card::Mountain,
                    Card::Mountain,
                    Card::Mountain,
                ],
            )
            .sticker_sheets(P0, WORDS)
            .actions(&[
                ME.casts(Card::BallsOfFire),
                Resolve,
                Resolve,
                ME.puts_no_sticker(),
                stack(0),
                THEM.life(20),
            ]),
        Scenario::new("returned to hand, it deals damage for the o's it last had")
            .interaction(&[Card::Boomerang])
            .hand(
                P0,
                &[Card::BallsOfFire, Card::Boomerang, Prop::ColorlessCreature],
            )
            .battlefield(
                P0,
                &[
                    Card::Mountain,
                    Card::Mountain,
                    Card::Mountain,
                    Card::Mountain,
                    Card::Island,
                    Card::Island,
                ],
            )
            .sticker_sheets(P0, WORDS)
            .actions(&[
                ME.casts(Card::BallsOfFire),
                Resolve,
                Resolve,
                ME.puts_sticker(2, 2),
                ME.puts_words_after(0),
                ME.targets_player(THEM),
                ME.casts(Card::Boomerang),
                ME.targets(Card::BallsOfFire),
                Resolve,
                Resolve,
                THEM.life(18),
            ]),
    ];
}
