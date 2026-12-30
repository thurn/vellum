// Generated from the card store by `just card header`: notes go below the end marker.
//! Colorstorm Stallion {1}{U}{R}
//! Creature — Elemental Horse, 3/3
//!
//! Ward {1}, haste
//! Opus — Whenever you cast an instant or sorcery spell, this creature gets +1/+1 until end of
//! turn. If five or more mana was spent to cast that spell, create a token that's a copy of this
//! creature.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ColorstormStallion
    .keywords(Keywords::HASTE)
    .abilities(&[
        Ability::ward(Cost::mana(mana("{1}"))),
        Ability::triggered(&Trigger::casts(Players::You, instant_or_sorcery())).effect(&sequence(
            &[
                modify(this(), &[Modification::ModifyPt(1, 1)], Duration::EndOfTurn),
                if_then(
                    Condition::Compare(
                        Amount::Paid(PaidAmount::ManaSpent(Objects::TriggeredOn)),
                        Comparison::AtLeast,
                        Amount::Fixed(5),
                    ),
                    &create_copy(you(), this()),
                ),
            ],
        )),
    ])
    .wordings(&[Wording::of(1).refers(&[(1, Reference::That(ReferenceNoun::Spell))])])
    .flavor_words(&[FlavorWord::new(1, "Opus")])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const STALLION: &str = Card::ColorstormStallion;
    const BURST: &str = Card::BurstLightning;
    const ROIL: &str = Card::IntoTheRoil;
    const TARGET: &str = Prop::Flier;

    const fn kicks(card: &'static str) -> Action {
        Action::Cast {
            player: P0,
            card,
            face: FaceIx::FRONT,
            costs: Castings::only(0),
        }
    }

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("five mana spent, four of it on a kicker, copies the Stallion")
            .interaction(&[BURST])
            .battlefield(
                P0,
                &[
                    STALLION,
                    Card::Mountain,
                    Card::Mountain,
                    Card::Mountain,
                    Card::Mountain,
                    Card::Mountain,
                ],
            )
            .hand(P0, &[BURST])
            .actions(&[
                kicks(BURST),
                ME.targets_player(THEM),
                Resolve,
                ME.controls(STALLION, 2),
            ]),
        Scenario::new("four mana spent, two of it on a kicker, only pumps the Stallion")
            .interaction(&[ROIL])
            .battlefield(
                P0,
                &[
                    STALLION,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                    Card::Island,
                ],
            )
            .battlefield(P1, &[TARGET])
            .hand(P0, &[ROIL])
            .actions(&[
                kicks(ROIL),
                ME.targets(TARGET),
                Resolve,
                ME.controls(STALLION, 1),
                ME.pt(STALLION, 4, 4),
            ]),
    ];
}
