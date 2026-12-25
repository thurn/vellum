// Generated from the card store by `just card header`: notes go below the end marker.
//! Virtue of Loyalty {3}{W}{W}
//! Enchantment
//!
//! At the beginning of your end step, put a +1/+1 counter on each creature you control. Untap those
//! creatures.
//!
//! Ardenvale Fealty {1}{W}
//! Instant — Adventure
//!
//! Create a 2/2 white Knight creature token with vigilance. (Then exile this card. You may cast the
//! enchantment later from exile.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static KNIGHT: CardDef = Token::KnightToken.keywords(Keywords::VIGILANCE).card();

pub static CARD: CardDef = card_with_shape(
    Card::VirtueOfLoyalty,
    PrintedShape::VirtueOfLoyalty,
    &[
        Printed::VirtueOfLoyalty.abilities(&[Ability::triggered(&Trigger::step(
            TurnStep::End,
            Players::You,
        ))
        .effect(&sequence(&[
            add_counters(
                permanents(Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Whose(&Players::You),
                ])),
                CounterKind::PlusOne,
                1,
            ),
            Effect::Untap(those()),
        ]))]),
        Printed::ArdenvaleFealty.abilities(&[Ability::spell().effect(&create_tokens(
            you(),
            &KNIGHT,
            1,
        ))]),
    ],
)
.creating(&[&KNIGHT]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("Ardenvale Fealty and then Virtue of Loyalty from exile")
                .hand(P0, &[Card::VirtueOfLoyalty])
                .battlefield(
                    P0,
                    &[
                        Prop::Vanilla,
                        Card::Plains,
                        Card::Plains,
                        Card::Plains,
                        Card::Plains,
                        Card::Plains,
                        Card::Plains,
                        Card::Plains,
                    ],
                )
                .battlefield(P1, &[Prop::Vanilla])
                .actions(&[
                    ME.casts_face(Card::VirtueOfLoyalty, FaceIx::BACK),
                    Resolve,
                    ME.has(Zone::Exile, Card::VirtueOfLoyalty, 1),
                    ME.casts(Card::VirtueOfLoyalty),
                    Resolve,
                    ME.controls(Card::VirtueOfLoyalty, 1),
                ]),
        ];
}
