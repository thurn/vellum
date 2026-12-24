// Generated from the card store by `just card header`: notes go below the end marker.
//! Riptide Entrancer {1}{U}{U}
//! Creature — Human Wizard, 1/1
//!
//! Whenever this creature deals combat damage to a player, you may sacrifice it. If you do, gain
//! control of target creature that player controls. (This effect lasts indefinitely.)
//! Morph {U}{U} (You may cast this card face down as a 2/2 creature for {3}. Turn it face up any
//! time for its morph cost.)
// End of the generated card header.
// Provisional (unread ba5a453bae51, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::RiptideEntrancer
    .abilities(&[
        Ability::triggered(&Trigger::DEALS_COMBAT_DAMAGE_TO_A_PLAYER)
            .target(
                &TargetSpec::one(TargetKind::Permanent, Filter::Types(Types::CREATURE))
                    .that_player_controls(),
            )
            .effect(&sequence(&[
                may(you(), &sacrifice(this())),
                if_then(
                    Condition::Did,
                    &modify(target(), &[Modification::Control], Duration::Indefinite),
                ),
            ])),
    ])
    .casting(&[CastingOption::Morph(Cost::mana(mana("{U}{U}")))])
    .card();
