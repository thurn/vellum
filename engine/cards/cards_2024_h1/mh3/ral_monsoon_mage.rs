// Generated from the card store by `just card header`: notes go below the end marker.
//! Ral, Monsoon Mage {1}{R}
//! Legendary Creature — Human Wizard, 1/3
//!
//! Instant and sorcery spells you cast cost {1} less to cast.
//! Whenever you cast an instant or sorcery spell during your turn, flip a coin. If you lose the
//! flip, Ral deals 1 damage to you. If you win the flip, you may exile Ral. If you do, return him
//! to the battlefield transformed under his owner's control.
//!
//! Ral, Leyline Prodigy
//! Legendary Planeswalker — Ral, loyalty 2
//!
//! Ral enters with an additional loyalty counter on him for each instant and sorcery spell you've
//! cast this turn.
//! +1: Until your next turn, instant and sorcery spells you cast cost {1} less to cast.
//! −2: Ral deals 2 damage divided as you choose among one or two targets. Draw a card if you
//! control a blue permanent other than Ral.
//! −8: Exile the top eight cards of your library. You may cast instant and sorcery spells from
//! among them this turn without paying their mana costs.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const SPELLS_COST_LESS: RuleChange =
    RuleChange::spell_costs(Players::You, instant_or_sorcery(), SpellCost::Less(1));
const CONTROLS_OTHER_BLUE_PERMANENT: Condition = Condition::Compare(
    Amount::Count(&Objects::Other(&permanents(Filter::All(&[
        Filter::Colors(Colors::BLUE),
        yours(),
    ])))),
    Comparison::AtLeast,
    Amount::Fixed(1),
);

pub static CARD: CardDef = card_with_shape(
    Card::RalMonsoonMage,
    PrintedShape::RalMonsoonMage,
    &[
        Printed::RalMonsoonMage.abilities(&[
            Ability::rule_change(&SPELLS_COST_LESS),
            Ability::triggered(&Trigger::casts(Players::You, instant_or_sorcery()))
                .triggers_while(&Condition::TurnOf(Players::You))
                .effect(&sequence(&[
                    flip_coin(you()),
                    if_else(
                        if_you_lose_the_flip(),
                        &deal_damage_to(you(), 1),
                        &sequence(&[
                            may(you(), &exile(this())),
                            if_then(if_you_do(), &return_transformed(those())),
                        ]),
                    ),
                ])),
        ]),
        Printed::RalLeylineProdigy.abilities(&[
            Ability::replacing(&Replacement::enters_with_counters(
                CounterKind::Loyalty,
                &Amount::Tally(
                    Players::You,
                    Tally::InstantsAndSorceriesCast,
                    Span::ThisTurn,
                ),
            )),
            // +1
            Ability::loyalty(1)
                .effect(&change_rule(&SPELLS_COST_LESS, Duration::UntilYourNextTurn)),
            // −2
            Ability::loyalty(-2)
                .target(&TargetSpec::any_target().range(1, 2))
                .effect(&sequence(&[
                    deal_divided(2),
                    if_then(CONTROLS_OTHER_BLUE_PERMANENT, &draw(you(), 1)),
                ])),
            // −8
            Ability::loyalty(-8).effect(&sequence(&[
                exile(top_of_library(&Players::You, 8)),
                permit_cast(
                    you(),
                    those(),
                    Duration::EndOfTurn,
                    CastTerms::PLAIN
                        .free()
                        .worded_this_turn()
                        .spells(&instant_or_sorcery()),
                ),
            ])),
        ]),
    ],
);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const RAL: &str = "Ral, Leyline Prodigy";

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("Ral's −8 lets the Adventure of a creature card be cast and no creature")
                .interaction(&[Card::BonecrusherGiant])
                .permanents(
                    P0,
                    &[Permanent::new(Card::RalMonsoonMage)
                        .transformed()
                        .counters(CounterKind::Loyalty, 9)],
                )
                .library(
                    P0,
                    &[
                        Card::BonecrusherGiant,
                        Prop::Vanilla,
                        Card::Island,
                        Card::Island,
                        Card::Island,
                        Card::Island,
                        Card::Island,
                        Card::Island,
                        Card::Plains,
                    ],
                )
                .actions(&[
                    ME.activates(RAL, 3),
                    Resolve,
                    ME.has(Zone::Exile, Card::Island, 6),
                    Action::assert(Assertion::CastAvailable {
                        player: P0,
                        zone: Zone::Exile,
                        card: Prop::Vanilla,
                        available: false,
                    }),
                    ME.casts_face(Card::BonecrusherGiant, FaceIx::BACK),
                    ME.targets_player(THEM),
                    Resolve,
                    THEM.life(18),
                ]),
        ];
}
