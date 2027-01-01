// Generated from the card store by `just card header`: notes go below the end marker.
//! Call the Spirit Dragons {W}{U}{B}{R}{G}
//! Enchantment
//!
//! Dragons you control have indestructible.
//! At the beginning of your upkeep, for each color, put a +1/+1 counter on a Dragon you control of
//! that color. If you put +1/+1 counters on five Dragons this way, you win the game.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "Dragons you control".
const YOUR_DRAGONS: Filter = Filter::All(&[
    Filter::Subtype(Subtype::Dragon),
    Filter::Whose(&Players::You),
]);

pub static CARD: CardDef = Printed::CallTheSpiritDragons
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: permanents(YOUR_DRAGONS),
            condition: None,
            modifications: &[Modification::AddKeywords(Keywords::INDESTRUCTIBLE)],
        }),
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You)).effect(&sequence(&[
            for_each_color(&sequence(&[
                choose(
                    you(),
                    permanents(Filter::All(&[
                        Filter::Subtype(Subtype::Dragon),
                        Filter::Whose(&Players::You),
                        Filter::Chosen(ChosenKind::Color),
                    ])),
                    Prompt::new(Purpose::ChooseOfColor).most(1),
                ),
                add_counters(those(), CounterKind::PlusOne, 1),
            ])),
            Effect::If {
                condition: Condition::Compare(
                    Amount::Count(&those()),
                    Comparison::AtLeast,
                    Amount::Fixed(5),
                ),
                then: &Effect::Turn(TurnEffect::WinGame(Players::You)),
                otherwise: None,
            },
        ])),
    ])
    .card();
