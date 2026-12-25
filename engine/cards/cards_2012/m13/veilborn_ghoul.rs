// Generated from the card store by `just card header`: notes go below the end marker.
//! Veilborn Ghoul {4}{B}
//! Creature — Zombie, 4/1
//!
//! This creature can't block.
//! Whenever a Swamp you control enters, you may return this card from your graveyard to your hand.
// End of the generated card header.
// Provisional (unread 27ff7497cf43, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
const TRIGGER_0: Trigger = Trigger::of(
    vellum_card::TriggerEvent::Enters,
    vellum_card::Subject::A(Filter::All(&[
        Filter::Subtype(Subtype::Swamp),
        Filter::Whose(&Players::You),
    ])),
);

pub static CARD: CardDef = Printed::VeilbornGhoul
    .abilities(&[
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::Block(Objects::This),
            when: When::Never,
        }),
        Ability::triggered(&TRIGGER_0)
            .in_graveyard()
            .effect(&may(you(), &return_to_hand(this()))),
    ])
    .card();
