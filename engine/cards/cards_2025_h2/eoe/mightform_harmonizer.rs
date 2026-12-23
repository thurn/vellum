// Generated from the card store by `just card header`: notes go below the end marker.
//! Mightform Harmonizer {2}{G}{G}
//! Creature — Insect Druid, 4/4
//!
//! Landfall — Whenever a land you control enters, double the power of target creature you control
//! until end of turn.
//! Warp {2}{G} (You may cast this card from your hand for its warp cost. Exile this creature at the
//! beginning of the next end step, then you may cast it from exile on a later turn.)
// End of the generated card header.
// Provisional (proof, rulings, sampled): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MightformHarmonizer
    .abilities(&[Ability::triggered(&Trigger::of(
        TriggerEvent::Enters,
        vellum_card::Subject::A(Filter::All(&[land(), yours()])),
    ))
    .target(&TargetSpec::permanent(Filter::All(&[
        Filter::Types(Types::CREATURE),
        yours(),
    ])))
    // CR 701.10c: a power below 0 gets -X/-0, X being how far below. An amount is never
    // negative, so each change does nothing when the other applies.
    .effect(&modify(
        target(),
        &[
            Modification::plus_pt_by(&Amount::Power(target()), &Amount::Fixed(0)),
            Modification::minus_pt_by(
                &Amount::Difference(&Amount::Fixed(0), &Amount::Power(target())),
                &Amount::Fixed(0),
            ),
        ],
        Duration::EndOfTurn,
    ))
    .landfall()])
    .casting(&[CastingOption::warp(mana("{2}{G}"))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[
        // CR 701.10b, CR 701.10c: doubling a power of -4 gives -4/-0 more.
        Scenario::new("Landfall doubles a negative power downward")
            .interaction(&[Card::MarshGas])
            .battlefield(
                P0,
                &[
                    Card::MightformHarmonizer,
                    Card::GrizzlyBears,
                    Card::Swamp,
                    Card::Swamp,
                ],
            )
            .hand(P0, &[Card::MarshGas, Card::MarshGas, Card::Forest])
            .actions(&[
                ME.casts(Card::MarshGas),
                Resolve,
                ME.casts(Card::MarshGas),
                Resolve,
                ME.pt(Card::GrizzlyBears, -2, 2),
                ME.plays(Card::Forest),
                ME.targets(Card::GrizzlyBears),
                Resolve,
                ME.pt(Card::GrizzlyBears, -4, 2),
            ]),
    ];
}
