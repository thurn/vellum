// Generated from the card store by `just card header`: notes go below the end marker.
//! Gigapede {3}{G}{G}
//! Creature — Insect, 6/1
//!
//! Shroud (This creature can't be the target of spells or abilities.)
//! At the beginning of your upkeep, if this card is in your graveyard, you may discard a card. If
//! you do, return this card to your hand.
// End of the generated card header.
// Provisional (unread da827dfd2edf, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Gigapede
    .keywords(Keywords::SHROUD)
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You))
            .in_graveyard()
            .only_if(&exists(&this_card_in_graveyard()))
            .effect(&sequence(&[
                may(you(), &discard(you(), 1)),
                if_then(Condition::Did, &return_to_hand(this())),
            ])),
    ])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::Name)])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const CARD: &str = Card::Gigapede;
    const CRYPT: &str = Card::TormodsCrypt;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("Exiled in response, it asks for nothing")
            .interaction(&[CRYPT])
            .at(2, P1, TurnStep::End)
            .graveyard(P0, &[CARD])
            .hand(P0, &[Prop::Vanilla])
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
            .hand(P0, &[Prop::Vanilla])
            .actions(&[
                advance_to(3, TurnStep::Upkeep),
                Resolve,
                ME.yes(),
                ME.has(Zone::Hand, CARD, 1),
            ]),
    ];
}
