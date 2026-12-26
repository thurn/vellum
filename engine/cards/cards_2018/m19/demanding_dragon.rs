// Generated from the card store by `just card header`: notes go below the end marker.
//! Demanding Dragon {3}{R}{R}
//! Creature — Dragon, 5/5
//!
//! Flying
//! When this creature enters, it deals 5 damage to target opponent unless that player sacrifices a
//! creature of their choice.
// End of the generated card header.
// Provisional (ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::DemandingDragon
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::triggered(&Trigger::ENTERS)
        .target(&TargetSpec::opponent())
        .effect(&unless(
            &deal_damage_to(target_player(), 5),
            target_player(),
            Cost::of_parts(&[CostPart::sacrifice(Filter::Types(Types::CREATURE))]),
        ))])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::It)])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const DRAGON: &str = Card::DemandingDragon;

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("An opponent with no creature takes 5 damage")
            .hand(P0, &[DRAGON])
            .battlefield(P0, &[Card::Mountain; 5])
            .actions(&[ME.casts(DRAGON), Resolve, Resolve, THEM.life(15)]),
        Scenario::new("In a three-player game only the targeted opponent can be made to pay")
            .seats(3)
            .hand(P0, &[DRAGON])
            .battlefield(P0, &[Card::Mountain; 5])
            .battlefield(P1, &[Prop::Vanilla])
            .actions(&[
                ME.casts(DRAGON),
                Resolve,
                ME.targets_player(Player(P2)),
                Resolve,
                Player(P2).life(15),
                Player(P1).life(20),
                Player(P1).controls(Prop::Vanilla, 1),
            ]),
    ];
}
