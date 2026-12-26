// Generated from the card store by `just card header`: notes go below the end marker.
//! Biting-Palm Ninja {2}{B}
//! Creature — Human Ninja, 3/3
//!
//! Ninjutsu {2}{B}
//! This creature enters with a menace counter on it.
//! Whenever this creature deals combat damage to a player, you may remove a menace counter from it.
//! When you do, that player reveals their hand and you choose a nonland card from it. Exile that
//! card.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BitingPalmNinja
    .abilities(&[
        Ability::ninjutsu(mana("{2}{B}")),
        Ability::replacing(&Replacement::enters_with_counters(
            CounterKind::Menace,
            &Amount::Fixed(1),
        )),
        Ability::triggered(&Trigger::DEALS_COMBAT_DAMAGE_TO_A_PLAYER).effect(&sequence(&[
            may(you(), &remove_counters(this(), CounterKind::Menace, 1)),
            reflexive(Condition::Did, 3),
        ])),
        Ability::triggered(&Trigger::REFLEXIVE).effect(&sequence(&[
            reveal(hand_of(&that_player())),
            choose(
                you(),
                cards_in(Zone::Hand, &that_player(), nonland()),
                Prompt::new(Purpose::Choose).most(1),
            ),
            exile(those()),
        ])),
    ])
    .wordings(&[
        Wording::of(1).refers(&[(1, Reference::It)]),
        Wording::of(2).refers(&[(1, Reference::It)]),
    ])
    .card();
