// Generated from the card store by `just card header`: notes go below the end marker.
//! Wick, the Whorled Mind {3}{B}
//! Legendary Creature — Rat Warlock, 2/4
//!
//! Whenever Wick or another Rat you control enters, create a 1/1 black Snail creature token if you
//! don't control a Snail. Otherwise, put a +1/+1 counter on a Snail you control.
//! {U}{B}{R}, Sacrifice a Snail: Wick deals damage equal to the sacrificed creature's power to each
//! opponent. Then draw cards equal to the sacrificed creature's power.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::Subject;

static SNAIL: CardDef = Token::SnailToken.card();
const SNAILS: Filter = Filter::All(&[Filter::Subtype(Subtype::Snail), yours()]);

pub static CARD: CardDef = Printed::WickTheWhorledMind
    .abilities(&[
        Ability::triggered(&Trigger::of(
            TriggerEvent::Enters,
            Subject::ThisOr(Filter::All(&[Filter::Subtype(Subtype::Rat), yours()])),
        ))
        .effect(&if_else(
            Condition::Not(&exists(&permanents(SNAILS))),
            &create_tokens(you(), &SNAIL, 1),
            &sequence(&[
                choose(
                    you(),
                    permanents(SNAILS),
                    Prompt::new(Purpose::Choose).most(1),
                ),
                add_counters(those(), CounterKind::PlusOne, 1),
            ]),
        )),
        Ability::activated(Cost::of(
            mana("{U}{B}{R}"),
            &[CostPart::sacrifice(Filter::Subtype(Subtype::Snail))],
        ))
        .effect(&sequence(&[
            Effect::DealDamage {
                to: Recipients::Players(each_opponent()),
                amount: Amount::Power(Objects::Paid(CostAction::Sacrifice)),
            },
            Effect::Draw {
                player: you(),
                count: Amount::Power(Objects::Paid(CostAction::Sacrifice)),
            },
        ])),
    ])
    .card()
    .creating(&[&SNAIL]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const WICK: &str = Card::WickTheWhorledMind;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("Wick's ability deals damage and draws by the sacrificed Snail's power")
                .battlefield(
                    P0,
                    &[
                        Card::Swamp,
                        Card::Swamp,
                        Card::Swamp,
                        Card::Swamp,
                        Card::Swamp,
                        Card::Island,
                        Card::Island,
                        Card::Island,
                        Card::Island,
                        Card::Mountain,
                        Card::Mountain,
                        Card::Mountain,
                        Card::Mountain,
                    ],
                )
                .hand(P0, &[WICK])
                .library(P0, &[Card::Forest, Card::Forest])
                .actions(&[
                    ME.casts(WICK),
                    Resolve,
                    Resolve,
                    ME.controls("Snail Token", 1),
                    ME.activates(WICK, 1),
                    Resolve,
                    THEM.life(19),
                    ME.has(Zone::Hand, Card::Forest, 1),
                ]),
        ];
}
