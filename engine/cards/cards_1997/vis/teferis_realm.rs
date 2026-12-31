// Generated from the card store by `just card header`: notes go below the end marker.
//! Teferi's Realm {1}{U}{U}
//! World Enchantment
//!
//! At the beginning of each player's upkeep, that player chooses artifact, creature, land, or
//! non-Aura enchantment. All nontoken permanents of that type phase out. (While they're phased out,
//! they're treated as though they don't exist. Each one phases in before its controller untaps
//! during their next untap step.)
// End of the generated card header.
// Provisional (no-oracle, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::TeferisRealm
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::EachPlayer)).effect(
            &Effect::Choice(ChoiceEffect::OneOfBy {
                player: that_player(),
                effects: &[
                    phase_out(permanents(Filter::All(&[
                        Filter::Types(Types::ARTIFACT),
                        Filter::Not(&Filter::Token),
                    ]))),
                    phase_out(permanents(Filter::All(&[
                        Filter::Types(Types::CREATURE),
                        Filter::Not(&Filter::Token),
                    ]))),
                    phase_out(permanents(Filter::All(&[
                        Filter::Types(Types::LAND),
                        Filter::Not(&Filter::Token),
                    ]))),
                    phase_out(permanents(Filter::All(&[
                        Filter::Types(Types::ENCHANTMENT),
                        Filter::Not(&Filter::Subtype(Subtype::Aura)),
                        Filter::Not(&Filter::Token),
                    ]))),
                ],
                villainous: false,
            }),
        ),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const REALM: &str = "Teferi's Realm";

    pub const SCENARIOS: &[Scenario] = &[
        // The player whose upkeep it is chooses the type, and every player's nontoken
        // permanents of it phase out, until their controllers untap.
        Scenario::new("Teferi's Realm phases out the type its upkeep's player chooses")
            .at(1, P1, TurnStep::PrecombatMain)
            .battlefield(P0, &[REALM, Prop::Vanilla])
            .battlefield(P1, &[Prop::GreenCreature])
            .actions(&[
                THEM.done_attacking(),
                advance_to(2, TurnStep::Upkeep),
                Resolve,
                ME.answers(DecisionKind::Mode, Pick::Number { n: 1 }),
                ME.controls(Prop::Vanilla, 0),
                THEM.controls(Prop::GreenCreature, 0),
                ME.controls(REALM, 1),
            ]),
    ];
}
