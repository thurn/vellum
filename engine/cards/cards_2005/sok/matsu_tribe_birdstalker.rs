// Generated from the card store by `just card header`: notes go below the end marker.
//! Matsu-Tribe Birdstalker {2}{G}{G}
//! Creature — Snake Warrior Archer, 2/2
//!
//! Whenever this creature deals combat damage to a creature, tap that creature and it doesn't untap
//! during its controller's next untap step.
//! {G}: This creature gains reach until end of turn. (It can block creatures with flying.)
// End of the generated card header.
// Provisional (unread 45a38bf715a4, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MatsuTribeBirdstalker
    .abilities(&[
        Ability::triggered(&Trigger::DEALS_COMBAT_DAMAGE_TO_A_CREATURE).effect(&sequence(&[
            Effect::Tap(that_card()),
            skip_next_untap(that_card()),
        ])),
        Ability::activated(Cost::mana(mana("{G}"))).effect(&modify(
            this(),
            &[Modification::AddKeywords(Keywords::REACH)],
            Duration::EndOfTurn,
        )),
    ])
    .card();
