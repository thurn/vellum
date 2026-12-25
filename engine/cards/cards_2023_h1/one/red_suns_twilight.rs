// Generated from the card store by `just card header`: notes go below the end marker.
//! Red Sun's Twilight {X}{R}{R}
//! Sorcery
//!
//! Destroy up to X target artifacts. If X is 5 or more, for each artifact destroyed this way,
//! create a token that's a copy of it. Those tokens gain haste. Exile them at the beginning of the
//! next end step.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// Ability 1 exiles the tokens, which it carries. The destroy instruction's outcome is what it
/// destroyed, so each of those is copied once.
pub static CARD: CardDef = Printed::RedSunsTwilight
    .abilities(&[
        Ability::spell()
            .target(&TargetSpec::up_to_x(
                TargetKind::Permanent,
                Filter::Types(Types::ARTIFACT),
            ))
            .effect(&sequence(&[
                destroy(target()),
                if_then(
                    Condition::Compare(Amount::X, Comparison::AtLeast, Amount::Fixed(5)),
                    &sequence(&[
                        create_copy(you(), those()),
                        modify(
                            those(),
                            &[Modification::AddKeywords(Keywords::HASTE)],
                            Duration::Indefinite,
                        ),
                        delay_with(1, those()),
                    ]),
                ),
            ])),
        Ability::triggered(&Trigger::step(TurnStep::End, Players::EachPlayer).next())
            .effect(&exile(Objects::Carried)),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const TWILIGHT: &str = Card::RedSunsTwilight;
    const ARTIFACT: &str = Prop::Equipment;
    const MOUNTAIN: &str = Card::Mountain;

    pub const SCENARIOS: &[Scenario] = &[Scenario::new(
        "Red Sun's Twilight for 5 copies each destroyed artifact until the end step",
    )
    .hand(P0, &[TWILIGHT])
    .battlefield(
        P0,
        &[
            MOUNTAIN, MOUNTAIN, MOUNTAIN, MOUNTAIN, MOUNTAIN, MOUNTAIN, MOUNTAIN,
        ],
    )
    .battlefield(P1, &[ARTIFACT, ARTIFACT])
    .actions(&[
        ME.casts(TWILIGHT),
        ME.x(5),
        ME.target_count(2),
        Resolve,
        THEM.has(Zone::Graveyard, ARTIFACT, 2),
        ME.controls(ARTIFACT, 2),
        advance_to(1, TurnStep::End),
        Resolve,
        ME.controls(ARTIFACT, 0),
    ])];
}
