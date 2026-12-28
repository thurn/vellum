// Generated from the card store by `just card header`: notes go below the end marker.
//! Domri, Anarch of Bolas {1}{R}{G}
//! Legendary Planeswalker — Domri, loyalty 3
//!
//! Creatures you control get +1/+0.
//! +1: Add {R} or {G}. Creature spells you cast this turn can't be countered.
//! −2: Target creature you control fights target creature you don't control.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static CREATURE_SPELLS_UNCOUNTERABLE: RuleChange = RuleChange {
    players: Players::You,
    what: Governed::Counter(Objects::All {
        zone: Zone::Stack,
        filter: Filter::Types(Types::CREATURE),
    }),
    when: When::Never,
};

pub static CARD: CardDef = Printed::DomriAnarchOfBolas
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
            ])),
            condition: None,
            modifications: &[Modification::ModifyPt(1, 0)],
        }),
        Ability::activated(Cost::loyalty(1)).effect(&sequence(&[
            Effect::Mana(ManaGain::InAnyCombination {
                player: you(),
                amount: Amount::Fixed(1),
                colors: Colors::RED.union(Colors::GREEN),
            }),
            change_rule(&CREATURE_SPELLS_UNCOUNTERABLE, Duration::EndOfTurn),
        ])),
        Ability::activated(Cost::loyalty(-2))
            .targeting(&[
                TargetSpec::one(
                    TargetKind::Permanent,
                    Filter::All(&[Filter::Types(Types::CREATURE), Filter::Whose(&Players::You)]),
                ),
                TargetSpec::one(
                    TargetKind::Permanent,
                    Filter::All(&[
                        Filter::Types(Types::CREATURE),
                        Filter::Not(&Filter::Whose(&Players::You)),
                    ]),
                ),
            ])
            .effect(&fight(target(), nth_target(1))),
    ])
    .card();
