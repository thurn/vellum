// Generated from the card store by `just card header`: notes go below the end marker.
//! Temporal Firestorm {3}{R}{R}
//! Sorcery
//!
//! Kicker {1}{W} and/or {1}{U} (You may pay an additional {1}{W} and/or {1}{U} as you cast this
//! spell.)
//! Choose up to X creatures and/or planeswalkers you control, where X is the number of times this
//! spell was kicked. Those permanents phase out.
//! Temporal Firestorm deals 5 damage to each creature and each planeswalker.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const CREATURES_AND_PLANESWALKERS: Filter =
    Filter::Types(Types::CREATURE.union(Types::PLANESWALKER));

pub static CARD: CardDef = Printed::TemporalFirestorm
    .abilities(&[Ability::spell().effect(&sequence(&[
        Effect::ChooseCards {
            player: Players::You,
            among: permanents(Filter::All(&[CREATURES_AND_PLANESWALKERS, yours()])),
            count: Amount::Paid(PaidAmount::TimesKicked),
            limit: PickLimit::UpTo,
            prompt: Prompt::new(Purpose::Choose),
        },
        phase_out(those()),
        Effect::DealDamage {
            to: Recipients::Permanents(permanents(CREATURES_AND_PLANESWALKERS)),
            amount: Amount::Fixed(5),
        },
    ]))])
    .casting(&[
        CastingOption::Kicker {
            cost: mana("{1}{W}"),
            min_x: 0,
            parts: &[],
        },
        CastingOption::Kicker {
            cost: mana("{1}{U}"),
            min_x: 0,
            parts: &[],
        },
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("Temporal Firestorm kicked twice phases out two of your creatures")
                .hand(P0, &[Card::TemporalFirestorm])
                .battlefield(
                    P0,
                    &[
                        Card::Mountain,
                        Card::Mountain,
                        Card::Mountain,
                        Card::Mountain,
                        Card::Mountain,
                        Card::Mountain,
                        Card::Mountain,
                        Card::Plains,
                        Card::Island,
                        Prop::GreenCreature,
                        Prop::GreenWhiteCreature,
                    ],
                )
                .battlefield(P1, &[Prop::ColorlessCreature])
                .actions(&[
                    Action::Cast {
                        player: P0,
                        card: Card::TemporalFirestorm,
                        face: FaceIx::FRONT,
                        costs: Castings::only(0).with(1),
                    },
                    Resolve,
                    ME.picks_up_to(Prop::GreenCreature),
                    ME.picks_up_to(Prop::GreenWhiteCreature),
                    THEM.controls(Prop::ColorlessCreature, 0),
                ]),
        ];
}
