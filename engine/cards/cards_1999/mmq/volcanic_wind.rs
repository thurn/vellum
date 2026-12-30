// Generated from the card store by `just card header`: notes go below the end marker.
//! Volcanic Wind {4}{R}{R}
//! Sorcery
//!
//! Volcanic Wind deals X damage divided as you choose among any number of target creatures, where X
//! is the number of creatures on the battlefield as you cast this spell.
// End of the generated card header.
// Provisional (no-oracle, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

use vellum_card::SpecIx;
use vellum_card::effect::DividedTotal;

pub static CARD: CardDef = Printed::VolcanicWind
    .abilities(&[Ability::spell()
        .where_x()
        .target(&const { TargetSpec::creature().range(0, u8::MAX) })
        .effect(&Effect::DealDamage {
            to: Recipients::Permanents(target()),
            amount: Amount::Divided {
                spec: SpecIx::new(0),
                total: DividedTotal::Of(&Amount::Count(&permanents(Filter::Types(
                    Types::CREATURE,
                )))),
            },
        })])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const WIND: &str = Card::VolcanicWind;
    const BEAR: &str = Prop::GreenCreature;
    const FLIER: &str = Prop::Flier;

    pub const SCENARIOS: &[Scenario] = &[Scenario::setup()
        .hand(P0, &[WIND])
        .titled("Volcanic Wind divides damage equal to the number of creatures")
        .battlefield(P0, &[Card::Mountain; 6])
        .battlefield(P1, &[BEAR, FLIER, Prop::Vanilla])
        .actions(&[
            ME.casts(WIND),
            ME.target_count(2),
            ME.targets(BEAR),
            ME.targets(FLIER),
            ME.answers(DecisionKind::ChooseObject, Pick::Number { n: 2 }),
            Resolve,
            THEM.has(Zone::Graveyard, BEAR, 1),
            THEM.has(Zone::Graveyard, FLIER, 1),
            THEM.controls(Prop::Vanilla, 1),
        ])];
}
