// Generated from the card store by `just card header`: notes go below the end marker.
//! Thunderscape Master {2}{R}{R}
//! Creature — Human Wizard, 2/2
//!
//! {B}{B}, {T}: Target player loses 2 life and you gain 2 life.
//! {G}{G}, {T}: Creatures you control get +2/+2 until end of turn.
// End of the generated card header.
// Phase draft dcf37afef8d3: written by `just card ingest` and read by no one. Delete this line when you change this file by hand.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ThunderscapeMaster
    .abilities(&[
        Ability::activated(Cost::of(mana("{B}{B}"), &[CostPart::TAP]))
            .target(&TargetSpec::player())
            .effect(&sequence(&[
                lose_life(target_player(), 2),
                gain_life(you(), 2),
            ])),
        Ability::activated(Cost::of(mana("{G}{G}"), &[CostPart::TAP])).effect(&modify(
            permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
            ])),
            &[Modification::ModifyPt(2, 2)],
            Duration::EndOfTurn,
        )),
    ])
    .card();
