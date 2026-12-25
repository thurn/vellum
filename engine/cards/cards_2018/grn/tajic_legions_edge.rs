// Generated from the card store by `just card header`: notes go below the end marker.
//! Tajic, Legion's Edge {1}{R}{W}
//! Legendary Creature — Human Soldier, 3/2
//!
//! Haste
//! Mentor (Whenever this creature attacks, put a +1/+1 counter on target attacking creature with
//! lesser power.)
//! Prevent all noncombat damage that would be dealt to other creatures you control.
//! {R}{W}: Tajic gains first strike until end of turn.
// End of the generated card header.
// Provisional (unread c12debf65d57, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::Replaced;

pub static CARD: CardDef = Printed::TajicLegionsEdge
    .keywords(Keywords::HASTE)
    .abilities(&[
        Ability::mentor(),
        Ability::replacing(&Replacement {
            replaces: Replaced::Damage(&DamageMatch {
                to: Some(Recipients::Permanents(Objects::Other(&permanents(
                    Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
                )))),
                combat: Some(false),
                ..DamageMatch::ANY
            }),
            rewrite: Rewrite::PreventAll,
        }),
        Ability::activated(Cost::mana(mana("{R}{W}"))).effect(&modify(
            this(),
            &[Modification::AddKeywords(Keywords::FIRST_STRIKE)],
            Duration::EndOfTurn,
        )),
    ])
    .card();
