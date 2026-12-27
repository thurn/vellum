// Generated from the card store by `just card header`: notes go below the end marker.
//! Dragonrage {2}{R}
//! Instant
//!
//! Add {R} for each attacking creature you control. Until end of turn, attacking creatures you
//! control gain "{R}: This creature gets +1/+0 until end of turn."
// End of the generated card header.
// Provisional (unread de8753a229a6, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Dragonrage
    .abilities(&[Ability::spell().effect(&sequence(&[
        add_mana_of_kind(
            you(),
            ManaColor::Red,
            Amount::Count(&permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
                Filter::Attacking,
            ]))),
        ),
        modify(
            permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
                Filter::Attacking,
            ])),
            &[Modification::grant(0)],
            Duration::EndOfTurn,
        ),
    ]))])
    .grants(
        &[Ability::activated(Cost::mana(mana("{R}"))).effect(&modify(
            this(),
            &[Modification::ModifyPt(1, 0)],
            Duration::EndOfTurn,
        ))],
    )
    .card();
