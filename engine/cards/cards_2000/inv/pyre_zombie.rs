// Generated from the card store by `just card header`: notes go below the end marker.
//! Pyre Zombie {1}{B}{R}
//! Creature — Zombie, 2/1
//!
//! At the beginning of your upkeep, if this card is in your graveyard, you may pay {1}{B}{B}. If
//! you do, return it to your hand.
//! {1}{R}{R}, Sacrifice this creature: It deals 2 damage to any target.
// End of the generated card header.
// Provisional (unread 17d36a7ffff5, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::PyreZombie
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You))
            .in_graveyard()
            .only_if(&exists(&this_card_in_graveyard()))
            .effect(&sequence(&[
                may_pay(you(), mana("{1}{B}{B}")),
                if_then(if_you_do(), &return_to_hand(this())),
            ])),
        Ability::activated(Cost::of(mana("{1}{R}{R}"), &[CostPart::SACRIFICE]))
            .target(&TargetSpec::any_target())
            .effect(&deal_damage_to_any_target(2)),
    ])
    .wordings(&[
        Wording::of(0).refers(&[(1, Reference::It)]),
        Wording::of(1).refers(&[(1, Reference::It)]),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const CARD: &str = Card::PyreZombie;
    const CRYPT: &str = Card::TormodsCrypt;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("Exiled in response, it asks for nothing")
            .interaction(&[CRYPT])
            .at(2, P1, TurnStep::End)
            .graveyard(P0, &[CARD])
            .battlefield(P0, &[Card::Swamp; 3])
            .battlefield(P1, &[CRYPT])
            .actions(&[
                advance_to(3, TurnStep::Upkeep),
                stack(1),
                ME.passes(),
                THEM.activates(CRYPT, 0),
                THEM.targets_player(ME),
                Resolve,
                stack(0),
                ME.has(Zone::Exile, CARD, 1),
            ]),
        Scenario::new("It returns from the graveyard")
            .at(2, P1, TurnStep::End)
            .graveyard(P0, &[CARD])
            .battlefield(P0, &[Card::Swamp; 3])
            .actions(&[
                advance_to(3, TurnStep::Upkeep),
                Resolve,
                ME.yes(),
                ME.has(Zone::Hand, CARD, 1),
            ]),
    ];
}
