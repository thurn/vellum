// Generated from the card store by `just card header`: notes go below the end marker.
//! Hand of Vecna {3}
//! Legendary Artifact — Equipment
//!
//! At the beginning of combat on your turn, equipped creature or a creature you control named Vecna
//! gets +X/+X until end of turn, where X is the number of cards in your hand.
//! Equip—Pay 1 life for each card in your hand.
//! Equip {2}
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const CARDS_IN_HAND: Amount = Amount::Count(&hand_of(&Players::You));

/// "Equipped creature", whoever controls it, or "a creature you control named Vecna".
const HOST_OR_VECNA: Filter = Filter::AnyOf(&[
    Filter::OneOf(&Objects::AttachedTo),
    Filter::All(&[
        Filter::Types(Types::CREATURE),
        Filter::Whose(&Players::You),
        Filter::Named("Vecna"),
    ]),
]);

pub static CARD: CardDef = Printed::HandOfVecna
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::BeginningOfCombat, Players::You)).effect(
            &sequence(&[
                choose(
                    you(),
                    permanents(HOST_OR_VECNA),
                    Prompt::new(Purpose::Choose).most(1),
                ),
                modify(
                    those(),
                    &[Modification::plus_pt_by(&CARDS_IN_HAND, &CARDS_IN_HAND)],
                    Duration::EndOfTurn,
                ),
            ]),
        ),
        Ability::equip_for(Cost::part(&CostPart::LifeFor(&CARDS_IN_HAND))),
        Ability::equip(mana("{2}")),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const HAND: &str = Card::HandOfVecna;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new(
            "Hand of Vecna's life cost is one for each card in hand, and so is its bonus",
        )
        .permanents(P0, &[Permanent::new(HAND), Permanent::new(Prop::Vanilla)])
        .hand(P0, &[Card::Island, Card::Island, Card::Island])
        .actions(&[
            ME.activates(HAND, 1),
            ME.life(17),
            Resolve,
            advance_to(1, TurnStep::BeginningOfCombat),
            Resolve,
            ME.pt(Prop::Vanilla, 5, 4),
        ]),
        Scenario::new("Hand of Vecna can't be equipped for more life than its controller has")
            .permanents(P0, &[Permanent::new(HAND), Permanent::new(Prop::Vanilla)])
            .hand(P0, &[Card::Island, Card::Island, Card::Island])
            .life(P0, 2)
            .actions(&[ME.can_activate(HAND, false)]),
        Scenario::new("Hand of Vecna is equipped for no life with an empty hand")
            .permanents(P0, &[Permanent::new(HAND), Permanent::new(Prop::Vanilla)])
            .actions(&[ME.activates(HAND, 1), Resolve, ME.life(20)]),
    ];
}
