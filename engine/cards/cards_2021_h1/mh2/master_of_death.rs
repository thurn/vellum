// Generated from the card store by `just card header`: notes go below the end marker.
//! Master of Death {1}{U}{B}
//! Creature — Zombie Wizard, 3/1
//!
//! When this creature enters, surveil 2. (Look at the top two cards of your library, then put any
//! number of them into your graveyard and the rest on top of your library in any order.)
//! At the beginning of your upkeep, if this card is in your graveyard, you may pay 1 life. If you
//! do, return it to your hand.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MasterOfDeath
    .abilities(&[
        when_enters(&surveil(you(), 2)),
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You))
            .in_graveyard()
            .only_if(&exists(&this_card_in_graveyard()))
            .effect(&sequence(&[
                may_pay_cost(you(), Cost::of(ManaCost::NONE, &[CostPart::Life(1)])),
                if_then(if_you_do(), &return_to_hand(this())),
            ])),
    ])
    .wordings(&[Wording::of(1).refers(&[(1, Reference::It)])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const CARD: &str = Card::MasterOfDeath;
    const CRYPT: &str = Card::TormodsCrypt;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("Exiled in response, it asks for nothing")
            .interaction(&[CRYPT])
            .at(2, P1, TurnStep::End)
            .graveyard(P0, &[CARD])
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
            .actions(&[
                advance_to(3, TurnStep::Upkeep),
                Resolve,
                ME.yes(),
                ME.has(Zone::Hand, CARD, 1),
            ]),
    ];
}
