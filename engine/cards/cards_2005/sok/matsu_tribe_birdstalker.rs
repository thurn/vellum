// Generated from the card store by `just card header`: notes go below the end marker.
//! Matsu-Tribe Birdstalker {2}{G}{G}
//! Creature — Snake Warrior Archer, 2/2
//!
//! Whenever this creature deals combat damage to a creature, tap that creature and it doesn't untap
//! during its controller's next untap step.
//! {G}: This creature gains reach until end of turn. (It can block creatures with flying.)
// End of the generated card header.
// Phase draft 6653ba10d1be: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MatsuTribeBirdstalker
    .abilities(&[
        Ability::triggered(&Trigger::DEALS_COMBAT_DAMAGE_TO_A_CREATURE).effect(&sequence(&[
            Effect::Tap(Objects::TriggeredOn),
            skip_next_untap(Objects::TriggeredOn),
        ])),
        Ability::activated(Cost::mana(mana("{G}"))).effect(&modify(
            this(),
            &[Modification::AddKeywords(Keywords::REACH)],
            Duration::EndOfTurn,
        )),
    ])
    .card();
