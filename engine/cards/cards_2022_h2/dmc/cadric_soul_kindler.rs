// Generated from the card store by `just card header`: notes go below the end marker.
//! Cadric, Soul Kindler {2}{R}{W}
//! Legendary Creature — Dwarf Wizard, 4/3
//!
//! The "legend rule" doesn't apply to tokens you control.
//! Whenever another nontoken legendary permanent you control enters, you may pay {1}. If you do,
//! create a token that's a copy of it. That token gains haste. Sacrifice it at the beginning of the
//! next end step.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "Tokens you control".
const YOUR_TOKENS: Filter = Filter::All(&[Filter::Token, yours()]);

/// "Another nontoken legendary permanent you control enters".
const ANOTHER_LEGEND_ENTERS: Trigger = Trigger::of(
    TriggerEvent::Enters,
    vellum_card::Subject::Another(Filter::All(&[
        nontoken(),
        Filter::Supertypes(Supertypes::LEGENDARY),
        yours(),
    ])),
);

pub static CARD: CardDef = Printed::CadricSoulKindler
    .abilities(&[
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::LegendRule(permanents(YOUR_TOKENS)),
            when: When::Never,
        }),
        Ability::triggered(&ANOTHER_LEGEND_ENTERS).effect(&sequence(&[
            may_pay(you(), mana("{1}")),
            if_then(
                if_you_do(),
                &sequence(&[
                    create_copy(you(), Objects::TriggeredOn),
                    modify(
                        those(),
                        &[Modification::AddKeywords(Keywords::HASTE)],
                        Duration::Indefinite,
                    ),
                    delay_with(2, those()),
                ]),
            ),
        ])),
        Ability::triggered(&Trigger::step(TurnStep::End, Players::EachPlayer).next())
            .effect(&sacrifice(carried_objects_you_control())),
    ])
    .wordings(&[Wording::of(1).refers(&[
        (0, Reference::That(ReferenceNoun::Permanent)),
        (1, Reference::That(ReferenceNoun::Token)),
    ])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const CADRIC: &str = Card::CadricSoulKindler;
    const HOUND: &str = Card::IsamaruHoundOfKonda;

    pub const SCENARIOS: &[Scenario] = &[
        // The token and the original both stay, and the end step takes the token.
        Scenario::new("Cadric copies a legendary creature until the next end step")
            .battlefield(P0, &[CADRIC, Card::Plains, Card::Plains])
            .hand(P0, &[HOUND])
            .actions(&[
                ME.casts(HOUND),
                Resolve,
                Resolve,
                ME.yes(),
                ME.controls(HOUND, 2),
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.passes(),
                ME.done_attacking(),
                advance_to(1, TurnStep::End),
                Resolve,
                ME.controls(HOUND, 1),
            ]),
        // The legend rule sees only the nontoken permanents of a name.
        Scenario::new("Cadric leaves the legend rule to two cards of one name beside a token")
            .battlefield(
                P0,
                &[
                    CADRIC,
                    Card::Plains,
                    Card::Plains,
                    Card::Plains,
                    Card::Plains,
                ],
            )
            .hand(P0, &[HOUND, HOUND])
            .actions(&[
                ME.casts(HOUND),
                Resolve,
                Resolve,
                ME.yes(),
                ME.controls(HOUND, 2),
                ME.casts(HOUND),
                Resolve,
                ME.picks(HOUND),
                ME.has(Zone::Graveyard, HOUND, 1),
                ME.controls(HOUND, 2),
            ]),
    ];
}
