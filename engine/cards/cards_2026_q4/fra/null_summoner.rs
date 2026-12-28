// Generated from the card store by `just card header`: notes go below the end marker.
//! Null Summoner {2}{U}{B}
//! Creature — Human Warlock, 4/2
//!
//! When this creature enters, if you cast it, target opponent reveals their hand. You choose a
//! nonland card from it. Exile that card.
//! Threshold — As long as there are seven or more cards in your graveyard, you may cast the exiled
//! card, and mana of any type can be spent to cast that spell.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const THRESHOLD: Condition = Condition::Compare(
    Amount::Count(&graveyard_of(&Players::You)),
    Comparison::AtLeast,
    Amount::Fixed(7),
);

pub static CARD: CardDef = Printed::NullSummoner
    .abilities(&[
        Ability::triggered(&Trigger::ENTERS)
            .only_if(&Condition::Cast(Objects::This))
            .target(&TargetSpec::opponent())
            .effect(&sequence(&[
                reveal(hand_of(&target_player())),
                choose(
                    you(),
                    cards_in(Zone::Hand, &target_player(), nonland()),
                    Prompt::new(Purpose::Choose).most(1),
                ),
                exile_linked(those()),
            ])),
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::CastExiledWithThis {
                flash: false,
                any_mana: true,
                lands: false,
                pay_life: false,
            },
            when: When::AsUsual,
        })
        .only_if(&THRESHOLD),
    ])
    .flavor_words(&[FlavorWord::new(1, "Threshold")])
    .wordings(&[Wording::of(0)
        .says_you_at(&[1])
        .joined(&[Join::Stop, Join::Stop])
        .refers(&[
            (1, Reference::It),
            (2, Reference::It),
            (3, Reference::That(ReferenceNoun::Card)),
        ])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const SUMMONER: &str = Card::NullSummoner;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("Null Summoner's threshold casts the card it exiled")
                .battlefield(
                    P0,
                    &[
                        Card::Island,
                        Card::Island,
                        Card::Island,
                        Card::Island,
                        Card::Swamp,
                        Card::Swamp,
                        Card::Swamp,
                        Card::Swamp,
                    ],
                )
                .graveyard(
                    P0,
                    &[
                        Card::Plains,
                        Card::Plains,
                        Card::Plains,
                        Card::Plains,
                        Card::Plains,
                        Card::Plains,
                        Card::Plains,
                    ],
                )
                .hand(P0, &[SUMMONER])
                .hand(P1, &[Prop::Vanilla])
                .actions(&[
                    ME.casts(SUMMONER),
                    Resolve,
                    Resolve,
                    THEM.has(Zone::Exile, Prop::Vanilla, 1),
                    ME.casts(Prop::Vanilla),
                    Resolve,
                    ME.controls(Prop::Vanilla, 1),
                ]),
        ];
}
