// Generated from the card store by `just card header`: notes go below the end marker.
//! Auntie's Snitch {2}{B}
//! Creature — Goblin Rogue, 3/1
//!
//! This creature can't block.
//! Prowl {1}{B} (You may cast this for its prowl cost if you dealt combat damage to a player this
//! turn with a Goblin or Rogue.)
//! Whenever a Goblin or Rogue you control deals combat damage to a player, if this card is in your
//! graveyard, you may return this card to your hand.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::{CostKeyword, Dealing, DealtTo, Subject};

pub static CARD: CardDef = Printed::AuntiesSnitch
    .abilities(&[
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::Block(Objects::This),
            when: When::Never,
        }),
        Ability::triggered(&Trigger::deals_damage(
            Subject::A(Filter::AnyOf(&[
                Filter::All(&[
                    Filter::Subtype(Subtype::Goblin),
                    Filter::Whose(&Players::You),
                ]),
                Filter::All(&[
                    Filter::Subtype(Subtype::Rogue),
                    Filter::Whose(&Players::You),
                ]),
            ])),
            Dealing::Combat,
            DealtTo::Player,
        ))
        .in_graveyard()
        .only_if(&exists(&this_card_in_graveyard()))
        .effect(&may(you(), &return_to_hand(this_card_in_graveyard()))),
    ])
    .wordings(&[Wording::of(1).refers(&[(1, Reference::Name)])])
    .casting(&[CastingOption::keyed(CostKeyword::Prowl, mana("{1}{B}"))])
    .card();
