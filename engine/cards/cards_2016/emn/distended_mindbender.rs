// Generated from the card store by `just card header`: notes go below the end marker.
//! Distended Mindbender {8}
//! Creature — Eldrazi Insect, 5/5
//!
//! Emerge {5}{B}{B} (You may cast this spell by sacrificing a creature and paying the emerge cost
//! reduced by that creature's mana value.)
//! When you cast this spell, target opponent reveals their hand. You choose from it a nonland card
//! with mana value 3 or less and a card with mana value 4 or greater. That player discards those
//! cards.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DistendedMindbender
    .abilities(&[Ability::triggered(&Trigger::CAST)
        .on_the_stack()
        .target(&TargetSpec::opponent())
        .effect(&sequence(&[
            reveal(hand_of(&const { target_player() })),
            choose_one_of_each_in_order(
                you(),
                matching(
                    &const { hand_of(&const { target_player() }) },
                    Filter::AnyOf(&[
                        Filter::All(&[
                            Filter::Not(&Filter::Types(Types::LAND)),
                            mana_value_at_most(3),
                        ]),
                        mana_value_at_least(4),
                    ]),
                ),
                Prompt::new(Purpose::Choose),
            ),
            discard_cards(those()),
        ]))])
    .casting(&[CastingOption::emerge(
        mana("{5}{B}{B}"),
        &[CostPart::sacrifice(creature())],
    )])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const CARD: &str = Card::DistendedMindbender;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("Distended Mindbender takes the one cheap card when nothing is large")
            .hand(P0, &[CARD])
            .battlefield(P0, &[Card::Swamp; 8])
            .hand(P1, &[Prop::GreenCreature, Card::Island])
            .actions(&[
                ME.casts(CARD),
                Resolve,
                THEM.has(Zone::Graveyard, Prop::GreenCreature, 1),
                THEM.has(Zone::Hand, Card::Island, 1),
            ]),
        Scenario::new("Distended Mindbender takes the one large card when nothing is cheap")
            .hand(P0, &[CARD])
            .battlefield(P0, &[Card::Swamp; 8])
            .hand(P1, &[CARD, Card::Island])
            .actions(&[
                ME.casts(CARD),
                Resolve,
                THEM.has(Zone::Graveyard, CARD, 1),
                THEM.has(Zone::Hand, Card::Island, 1),
            ]),
    ];
}
