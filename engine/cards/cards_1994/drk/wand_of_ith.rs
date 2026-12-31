// Generated from the card store by `just card header`: notes go below the end marker.
//! Wand of Ith {4}
//! Artifact
//!
//! {3}, {T}: Target player reveals a card at random from their hand. If it's a land card, that
//! player discards it unless they pay 1 life. If it isn't a land card, the player discards it
//! unless they pay life equal to its mana value. Activate only during your turn.
// End of the generated card header.
// Provisional (proof, oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::WandOfIth
    .abilities(
        &[Ability::activated(Cost::of(mana("{3}"), &[CostPart::TAP]))
            .target(&TargetSpec::player())
            .effect(&sequence(&[
                choose_at_random(hand_of(&target_player())),
                reveal(those()),
                if_then(
                    exists(&Objects::Those),
                    &if_else(
                        Condition::Is(those(), Filter::Types(Types::LAND)),
                        &unless(
                            &discard_cards(those()),
                            target_player(),
                            Cost::part(&CostPart::Life(1)),
                        ),
                        &unless(
                            &discard_cards(those()),
                            target_player(),
                            Cost::part(&CostPart::LifeFor(&Amount::ManaValue(those()))),
                        ),
                    ),
                ),
            ]))
            .during_your_turn()],
    )
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const WAND: &str = Card::WandOfIth;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("A revealed land is kept for 1 life")
            .battlefield(P0, &[WAND, Card::Swamp, Card::Swamp, Card::Swamp])
            .hand(P1, &[Card::Forest])
            .actions(&[
                ME.activates(WAND, 0),
                ME.targets_player(THEM),
                Resolve,
                THEM.yes(),
                THEM.life(19),
                THEM.has(Zone::Hand, Card::Forest, 1),
            ]),
        Scenario::new("A revealed creature is discarded when its mana value isn't paid")
            .battlefield(P0, &[WAND, Card::Swamp, Card::Swamp, Card::Swamp])
            .hand(P1, &[Prop::GreenCreature])
            .actions(&[
                ME.activates(WAND, 0),
                ME.targets_player(THEM),
                Resolve,
                THEM.no(),
                THEM.life(20),
                THEM.has(Zone::Graveyard, Prop::GreenCreature, 1),
            ]),
    ];
}
