// Generated from the card store by `just card header`: notes go below the end marker.
//! Raiding Party {2}{R}
//! Enchantment
//!
//! This enchantment can't be the target of white spells or abilities from white sources.
//! Sacrifice an Orc: Each player may tap any number of untapped white creatures they control. For
//! each creature tapped this way, that player chooses up to two Plains. Then destroy all Plains
//! that weren't chosen this way by any player.
// End of the generated card header.
// Provisional (proof, oracle-gap, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const WHITE_CREATURES: Filter = Filter::All(&[
    Filter::Types(Types::CREATURE),
    Filter::Colors(Colors::WHITE),
]);
const PLAINS: Filter = Filter::Subtype(Subtype::Plains);

pub static CARD: CardDef = Printed::RaidingParty
    .abilities(&[
        Ability::rule_change(&RuleChange {
            players: Players::EachPlayer,
            what: Governed::TargetedBySource(Objects::This, Filter::Colors(Colors::WHITE)),
            when: When::Never,
        }),
        Ability::activated(Cost::part(
            &const { CostPart::sacrifice(Filter::Subtype(Subtype::Orc)) },
        ))
        .effect(&sequence(&[
            Effect::Choice(ChoiceEffect::ChooseAcrossPlayers {
                players: Players::EachPlayer,
                tap: &WHITE_CREATURES,
                each: 2,
                among: &PLAINS,
            }),
            destroy(permanents(Filter::All(&[
                PLAINS,
                Filter::Not(&Filter::OneOf(&Objects::Those)),
            ]))),
        ])),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const PARTY: &str = Card::RaidingParty;
    const ORC: &str = Card::BrassclawOrcs;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("A second player saves the Plains the first left, though all are alike")
                .battlefield(P0, &[PARTY, ORC, Prop::Flier])
                .battlefield(
                    P1,
                    &[
                        Prop::Flier,
                        Card::Plains,
                        Card::Plains,
                        Card::Plains,
                        Card::Plains,
                    ],
                )
                .actions(&[
                    ME.activates(PARTY, 1),
                    Resolve,
                    ME.picks_up_to(Prop::Flier),
                    ME.picks_up_to(Card::Plains),
                    ME.picks_up_to(Card::Plains),
                    THEM.picks_up_to(Prop::Flier),
                    THEM.picks_up_to(Card::Plains),
                    THEM.picks_up_to(Card::Plains),
                    THEM.controls(Card::Plains, 4),
                ])
                .interaction(&[ORC]),
            Scenario::new("A player may stop at one Plains for a creature tapped")
                .battlefield(P0, &[PARTY, ORC, Prop::Flier])
                .battlefield(P1, &[Card::Plains, Card::Plains])
                .actions(&[
                    ME.activates(PARTY, 1),
                    Resolve,
                    ME.picks_up_to(Prop::Flier),
                    ME.picks_up_to(Card::Plains),
                    ME.done_picking(),
                    THEM.controls(Card::Plains, 1),
                ])
                .interaction(&[ORC]),
        ];
}
