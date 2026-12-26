// Generated from the card store by `just card header`: notes go below the end marker.
//! Mercurial Transformation {1}{U}
//! Sorcery — Lesson
//!
//! Until end of turn, target nonland permanent loses all abilities and becomes your choice of a
//! blue Frog creature with base power and toughness 1/1 or a blue Octopus creature with base power
//! and toughness 4/4.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::MercurialTransformation
    .abilities(&[Ability::spell()
        .target(&TargetSpec::one(
            TargetKind::Permanent,
            Filter::Not(&Filter::Types(Types::LAND)),
        ))
        .effect(&Effect::Choice(ChoiceEffect::ModifyOneOf {
            objects: target(),
            duration: Duration::EndOfTurn,
            options: &[
                &[
                    Modification::LoseAllAbilities,
                    Modification::SetColors(Colors::BLUE),
                    Modification::SetSubtype(Subtype::Frog),
                    Modification::SetTypes(Types::CREATURE),
                    Modification::SetBasePt(&Amount::Fixed(1), &Amount::Fixed(1)),
                ],
                &[
                    Modification::LoseAllAbilities,
                    Modification::SetColors(Colors::BLUE),
                    Modification::SetSubtype(Subtype::Octopus),
                    Modification::SetTypes(Types::CREATURE),
                    Modification::SetBasePt(&Amount::Fixed(4), &Amount::Fixed(4)),
                ],
            ],
        }))])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const MERCURIAL: &str = Card::MercurialTransformation;
    const ANGEL: &str = Card::SerraAngel;
    // The spare Island can still be played after the spell resolves, so the game stops there
    // instead of passing the turn, where the effect would end.
    const BASE: Scenario = Scenario::setup()
        .hand(P0, &[MERCURIAL, Card::Island])
        .battlefield(P0, &[Card::Island, Card::Island])
        .battlefield(P1, &[ANGEL]);

    pub const SCENARIOS: &[Scenario] = &[
        BASE.titled("Mercurial Transformation: a blue Frog")
            .interaction(&[ANGEL])
            .actions(&[
                ME.casts(MERCURIAL),
                Resolve,
                ME.answers(DecisionKind::Mode, Pick::Number { n: 0 }),
                THEM.pt(ANGEL, 1, 1),
                THEM.has_subtype(ANGEL, Subtype::Frog, true),
                THEM.has_subtype(ANGEL, Subtype::Angel, false),
                THEM.colored(Zone::Battlefield, ANGEL, Colors::BLUE),
            ]),
        BASE.titled("Mercurial Transformation: a blue Octopus")
            .interaction(&[ANGEL])
            .actions(&[
                ME.casts(MERCURIAL),
                Resolve,
                ME.answers(DecisionKind::Mode, Pick::Number { n: 1 }),
                THEM.pt(ANGEL, 4, 4),
                THEM.has_subtype(ANGEL, Subtype::Octopus, true),
            ]),
    ];
}
