// Generated from the card store by `just card header`: notes go below the end marker.
//! Horde Ambusher {1}{R}
//! Creature — Human Berserker, 2/2
//!
//! Whenever this creature blocks, it deals 1 damage to you.
//! Morph—Reveal a red card in your hand. (You may cast this card face down as a 2/2 creature for
//! {3}. Turn it face up any time for its morph cost.)
//! When this creature is turned face up, target creature can't block this turn.
// End of the generated card header.
// Provisional (proof, oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::HordeAmbusher
    .abilities(&[
        Ability::triggered(&Trigger::BLOCKS).effect(&deal_damage_to(you(), 1)),
        Ability::triggered(&Trigger::TURNED_FACE_UP)
            .target(&TargetSpec::creature())
            .effect(&change_rule(
                &RuleChange {
                    players: Players::You,
                    what: Governed::Block(target()),
                    when: When::Never,
                },
                Duration::EndOfTurn,
            )),
    ])
    .casting(&[CastingOption::Morph(Cost::part(&CostPart::reveal(
        Filter::Colors(Colors::RED),
    )))])
    .card();
