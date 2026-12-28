// Generated from the card store by `just card header`: notes go below the end marker.
//! Brilliance Unleashed {4}{U}{R}
//! Sorcery
//!
//! Choose one or both —
//! • Brilliance Unleashed deals 5 damage to target creature.
//! • Choose target artifact card in your graveyard. Return it to the battlefield if it's an
//! artifact creature card. Otherwise, return it to the battlefield and it's a 3/3 Robot artifact
//! creature with flying.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::BrillianceUnleashed
    .abilities(&[Ability::modal(&Modal::choose(
        ModeCount::range(1, 2),
        &[
            Mode::new(
                &Effect::DealDamage {
                    to: Recipients::Permanents(target()),
                    amount: Amount::Fixed(5),
                },
                &[TargetSpec::creature()],
            ),
            Mode::new(
                &if_else(
                    Condition::Is(target(), Filter::Types(Types::CREATURE)),
                    &return_to_battlefield(target()),
                    &sequence(&[
                        return_to_battlefield(target()),
                        modify(
                            those(),
                            &[
                                Modification::AddTypes(Types::ARTIFACT.union(Types::CREATURE)),
                                Modification::AddSubtype(Subtype::Robot),
                                Modification::SetBasePt(&Amount::Fixed(3), &Amount::Fixed(3)),
                                Modification::AddKeywords(Keywords::FLYING),
                            ],
                            Duration::Indefinite,
                        ),
                    ]),
                ),
                &[TargetSpec::one(
                    TargetKind::GraveyardCard,
                    Filter::All(&[Filter::Types(Types::ARTIFACT), Filter::Whose(&Players::You)]),
                )],
            ),
        ],
    ))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const SPELL: &str = Card::BrillianceUnleashed;
    const PLATE: &str = Card::CommandersPlate;

    const BASE: Scenario = Scenario::new("base")
        .battlefield(
            P0,
            &[
                Card::Island,
                Card::Island,
                Card::Island,
                Card::Mountain,
                Card::Mountain,
                Card::Mountain,
            ],
        )
        .hand(P0, &[SPELL]);

    pub const SCENARIOS: &[Scenario] = &[
        BASE.titled("an artifact that is no creature returns as a 3/3 Robot")
            .interaction(&[Card::CommandersPlate])
            .graveyard(P0, &[PLATE])
            .actions(&[
                ME.casts(SPELL),
                Resolve,
                ME.creature(PLATE, true),
                ME.has_subtype(PLATE, Subtype::Robot, true),
                ME.pt(PLATE, 3, 3),
            ]),
        BASE.titled("an artifact creature card returns unchanged")
            .interaction(&[Card::HopeOfGhirapur])
            .graveyard(P0, &[Card::HopeOfGhirapur])
            .actions(&[
                ME.casts(SPELL),
                Resolve,
                ME.has_subtype(Card::HopeOfGhirapur, Subtype::Robot, false),
                ME.pt(Card::HopeOfGhirapur, 1, 1),
            ]),
    ];
}
