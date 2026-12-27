// Generated from the card store by `just card header`: notes go below the end marker.
//! Relentless Dead {B}{B}
//! Creature — Zombie, 2/2
//!
//! Menace (This creature can't be blocked except by two or more creatures.)
//! When this creature dies, you may pay {B}. If you do, return it to its owner's hand.
//! When this creature dies, you may pay {X}. If you do, return another target Zombie creature card
//! with mana value X from your graveyard to the battlefield.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RelentlessDead
    .keywords(Keywords::MENACE)
    .abilities(&[
        Ability::triggered(&Trigger::DIES).effect(&sequence(&[
            may_pay(you(), mana("{B}")),
            if_then(
                if_you_do(),
                &return_to_hand(that_card_from_your_graveyard()),
            ),
        ])),
        // The target is chosen as the ability goes on the stack, before anything is paid, so X is
        // its mana value.
        Ability::triggered(&Trigger::DIES)
            .target(
                &TargetSpec::graveyard_card(Filter::All(&[
                    creature(),
                    Filter::Subtype(Subtype::Zombie),
                    yours(),
                ]))
                .other_than_that(),
            )
            .effect(&sequence(&[
                may_pay_cost(
                    you(),
                    Cost::part(&CostPart::GenericFor(&Amount::ManaValue(target()))),
                ),
                if_then(if_you_do(), &return_to_battlefield(target())),
            ])),
    ])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::It), (2, Reference::It)])])
    .card();
