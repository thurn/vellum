// Generated from the card store by `just card header`: notes go below the end marker.
//! Dragon's Fire {1}{R}
//! Instant
//!
//! As an additional cost to cast this spell, you may reveal a Dragon card from your hand or choose
//! a Dragon you control.
//! Dragon's Fire deals 3 damage to target creature or planeswalker. If you revealed a Dragon card
//! or chose a Dragon as you cast this spell, Dragon's Fire deals damage equal to the power of that
//! card or creature instead.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const DRAGON: Objects = Objects::And(
    &Objects::All {
        zone: Zone::Hand,
        filter: Filter::All(&[
            Filter::Subtype(Subtype::Dragon),
            Filter::Whose(&Players::You),
        ]),
    },
    &permanents(Filter::All(&[Filter::Subtype(Subtype::Dragon), yours()])),
);

pub static CARD: CardDef = Printed::DragonsFire
    .casting(&[CastingOption::Additional {
        cost: ManaCost::NONE,
        parts: &[CostPart::choose(&DRAGON)],
    }])
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::Types(Types::CREATURE.union(Types::PLANESWALKER)),
        ))
        .effect(&if_else(
            Condition::Paid(CastingKind::Additional),
            &Effect::DealDamage {
                to: Recipients::Permanents(target()),
                amount: Amount::Power(Objects::Paid(CostAction::Choose)),
            },
            &Effect::DealDamage {
                to: Recipients::Permanents(target()),
                amount: Amount::Fixed(3),
            },
        ))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const FIRE: &str = Card::DragonsFire;
    const DRAGON: &str = Card::RedDragon;
    /// A 4/4, which 3 damage doesn't destroy and a 4/4 Dragon's power does.
    const FOE: &str = Card::WhiteDragon;

    /// Player 0 casts Dragon's Fire and pays its additional cost.
    const PAYS: Action = Action::Cast {
        player: P0,
        card: FIRE,
        face: FaceIx::FRONT,
        costs: Castings::only(0),
    };

    const SETUP: Scenario = Scenario::setup()
        .interaction(&[DRAGON, FOE])
        .battlefield(P0, &[Card::Mountain, Card::Mountain])
        .battlefield(P1, &[FOE]);

    pub const SCENARIOS: &[Scenario] = &[
        SETUP
            .titled("a Dragon card revealed from hand deals damage equal to its power")
            .hand(P0, &[FIRE, DRAGON])
            .actions(&[
                PAYS,
                ME.has(Zone::Hand, DRAGON, 1),
                Resolve,
                THEM.controls(FOE, 0),
            ]),
        SETUP
            .titled("without a Dragon it deals 3 damage")
            .hand(P0, &[FIRE, DRAGON])
            .actions(&[ME.casts(FIRE), Resolve, THEM.controls(FOE, 1)]),
        SETUP
            .titled("a chosen Dragon that leaves in response still counts its power")
            .battlefield(P0, &[Card::Mountain, Card::Mountain, DRAGON])
            .battlefield(P1, &[FOE, Card::Island, Card::Island, Card::Island])
            .hand(P0, &[FIRE])
            .hand(P1, &[Prop::Removal])
            .actions(&[
                PAYS,
                ME.targets(FOE),
                THEM.casts(Prop::Removal),
                THEM.targets(DRAGON),
                Resolve,
                ME.has(Zone::Hand, DRAGON, 1),
                THEM.controls(FOE, 0),
            ]),
    ];
}
