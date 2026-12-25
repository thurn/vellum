// Generated from the card store by `just card header`: notes go below the end marker.
//! Aetherling {4}{U}{U}
//! Creature — Shapeshifter, 4/5
//!
//! {U}: Exile this creature. Return it to the battlefield under its owner's control at the
//! beginning of the next end step.
//! {U}: This creature can't be blocked this turn.
//! {1}: This creature gets +1/-1 until end of turn.
//! {1}: This creature gets -1/+1 until end of turn.
// End of the generated card header.
// Provisional (unread 4de996df3d7b, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Aetherling
    .abilities(&[
        Ability::activated(Cost::mana(mana("{U}")))
            .effect(&sequence(&[exile(this()), delay_with(4, those())])),
        Ability::activated(Cost::mana(mana("{U}"))).effect(&change_rule(
            &RuleChange {
                players: Players::You,
                what: Governed::BeBlocked(this()),
                when: When::AsUsual,
            },
            Duration::EndOfTurn,
        )),
        Ability::activated(Cost::mana(mana("{1}"))).effect(&modify(
            this(),
            &[Modification::ModifyPt(1, -1)],
            Duration::EndOfTurn,
        )),
        Ability::activated(Cost::mana(mana("{1}"))).effect(&modify(
            this(),
            &[Modification::ModifyPt(-1, 1)],
            Duration::EndOfTurn,
        )),
        Ability::triggered(&Trigger::step(TurnStep::End, Players::EachPlayer).next())
            .effect(&return_to_battlefield(carried_object())),
    ])
    .card();
