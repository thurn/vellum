// Generated from the card store by `just card header`: notes go below the end marker.
//! Boros Challenger {R}{W}
//! Creature — Human Soldier, 2/3
//!
//! Mentor (Whenever this creature attacks, put a +1/+1 counter on target attacking creature with
//! lesser power.)
//! {2}{R}{W}: This creature gets +1/+1 until end of turn.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BorosChallenger
    .abilities(&[
        Ability::mentor(),
        Ability::activated(Cost::mana(mana("{2}{R}{W}"))).effect(&modify(
            this(),
            &[Modification::ModifyPt(1, 1)],
            Duration::EndOfTurn,
        )),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const CHALLENGER: &str = Card::BorosChallenger;
    const WEAKENED: &str = Prop::GreenCreature;
    /// The Challenger's power is 2. Ornithopter's is 0, the weakened creature's 1 and the last
    /// one's 2.
    const ATTACKERS: &[Permanent] = &[
        Permanent::new(CHALLENGER),
        Permanent::new(Prop::ColorlessCreature),
        Permanent::new(WEAKENED).counters(CounterKind::MinusOne, 1),
        Permanent::new(Prop::Vanilla),
    ];
    const ATTACK: [Action; 4] = [
        ME.attacks_with(CHALLENGER),
        ME.attacks_with(Prop::ColorlessCreature),
        ME.attacks_with(WEAKENED),
        ME.attacks_with(Prop::Vanilla),
    ];

    pub const SCENARIOS: &[Scenario] = &[
        // Two attackers have less power than the Challenger, so its controller chooses between
        // them. The attacker with equal power is no target.
        Scenario::new("Boros Challenger's mentor asks which weaker attacker")
            .permanents(P0, ATTACKERS)
            .actions(&[
                ATTACK[0],
                ATTACK[1],
                ATTACK[2],
                ATTACK[3],
                ME.deciding(DecisionKind::Target, 2),
            ]),
        Scenario::new("Boros Challenger mentors one of two weaker attackers")
            .permanents(P0, ATTACKERS)
            .actions(&[
                ATTACK[0],
                ATTACK[1],
                ATTACK[2],
                ATTACK[3],
                ME.targets(Prop::ColorlessCreature),
                Resolve,
                ME.pt(Prop::ColorlessCreature, 1, 3),
                ME.pt(WEAKENED, 1, 1),
                ME.pt(Prop::Vanilla, 2, 1),
            ]),
    ];
}
