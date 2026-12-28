// Generated from the card store by `just card header`: notes go below the end marker.
//! Kindle the Carnage {1}{R}{R}
//! Sorcery
//!
//! Discard a card at random. If you do, Kindle the Carnage deals damage equal to that card's mana
//! value to each creature. You may repeat this process any number of times.
// End of the generated card header.
// Provisional (oracle-gap, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const PROCESS: Effect = sequence(&[
    discard_at_random(you(), Amount::Fixed(1)),
    if_then(
        Condition::Did,
        &Effect::DealDamage {
            to: Recipients::Permanents(permanents(creature())),
            amount: Amount::ManaValue(those()),
        },
    ),
]);

pub static CARD: CardDef = Printed::KindleTheCarnage
    .abilities(&[Ability::spell().effect(&may_repeat(you(), &PROCESS))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const KINDLE: &str = Card::KindleTheCarnage;
    // Every card to discard has the same name, so a random discard is the same in every engine.
    const BEARS: &str = Prop::GreenCreature;
    const WOLF: &str = Prop::GreenWhiteCreature;
    const DRUDGE: &str = Card::DrudgeSkeletons;
    const GUARDIAN: &str = Card::SanctumGuardian;

    pub const SCENARIOS: &[Scenario] = &[
        // The Bears have lethal damage after one pass but stay until the spell has resolved, and
        // the second pass brings the 3/3 Wolf to lethal damage too.
        Scenario::new("Kindle the Carnage adds up damage over the passes its caster chooses")
            .hand(P0, &[KINDLE, BEARS, BEARS, BEARS])
            .battlefield(P0, &[Card::Mountain; 3])
            .battlefield(P1, &[BEARS, WOLF])
            .actions(&[
                ME.casts(KINDLE),
                Resolve,
                THEM.controls(BEARS, 1),
                ME.yes(),
                THEM.controls(WOLF, 1),
                ME.no(),
                THEM.controls(BEARS, 0),
                THEM.controls(WOLF, 0),
                ME.has(Zone::Hand, BEARS, 1),
                ME.has(Zone::Graveyard, BEARS, 2),
            ]),
        Scenario::new("Kindle the Carnage asks nothing once the hand is empty")
            .hand(P0, &[KINDLE, BEARS])
            .battlefield(P0, &[Card::Mountain; 3])
            .battlefield(P1, &[WOLF])
            .actions(&[
                ME.casts(KINDLE),
                Resolve,
                stack(0),
                ME.has(Zone::Graveyard, BEARS, 1),
                THEM.controls(WOLF, 1),
            ]),
        Scenario::new("one regeneration shield saves a creature from every pass of Kindle")
            .interaction(&[DRUDGE])
            .hand(P0, &[KINDLE, BEARS, BEARS])
            .battlefield(
                P0,
                &[
                    Card::Mountain,
                    Card::Mountain,
                    Card::Mountain,
                    Card::Swamp,
                    DRUDGE,
                ],
            )
            .actions(&[
                ME.activates(DRUDGE, 0),
                Resolve,
                ME.casts(KINDLE),
                Resolve,
                ME.yes(),
                stack(0),
                ME.controls(DRUDGE, 1),
            ]),
        // The shield prevents the first pass's 2 damage and the second pass's 2 aren't enough
        // for the 3/3.
        Scenario::new("a next-time shield prevents only one pass of Kindle's damage")
            .interaction(&[GUARDIAN])
            .hand(P0, &[KINDLE, BEARS, BEARS])
            .battlefield(
                P0,
                &[Card::Mountain, Card::Mountain, Card::Mountain, GUARDIAN],
            )
            .battlefield(P1, &[WOLF])
            .actions(&[
                ME.casts(KINDLE),
                ME.activates(GUARDIAN, 0),
                ME.targets(WOLF),
                ME.picks(KINDLE),
                Resolve,
                ME.yes(),
                stack(0),
                THEM.controls(WOLF, 1),
            ]),
    ];
}
