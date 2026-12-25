// Generated from the card store by `just card header`: notes go below the end marker.
//! Family's Favor {2}{G}
//! Enchantment
//!
//! Whenever you attack, put a shield counter on target attacking creature. Until end of turn, it
//! gains "Whenever this creature deals combat damage to a player, remove a shield counter from it.
//! If you do, draw a card." (If a creature with a shield counter on it would be dealt damage or
//! destroyed, remove a shield counter from it instead.)
// End of the generated card header.
// Provisional (unread 12a3da09b181, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::FamilysFavor
    .abilities(&[Ability::triggered(&Trigger::attack(Players::You))
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::All(&[Filter::Types(Types::CREATURE), Filter::Attacking]),
        ))
        .effect(&sequence(&[
            add_counters(target(), CounterKind::Shield, 1),
            modify(target(), &[Modification::grant(0)], Duration::EndOfTurn),
        ]))])
    .wordings(&[Wording::of(0).refers(&[
        (0, Reference::It),
        (1, Reference::Name),
        (2, Reference::It),
    ])])
    .grants(&[
        Ability::triggered(&Trigger::DEALS_COMBAT_DAMAGE_TO_A_PLAYER).effect(&sequence(&[
            remove_counters(this(), CounterKind::Shield, 1),
            if_then(Condition::Did, &draw(you(), 1)),
        ])),
    ])
    .card();
