// Generated from the card store by `just card header`: notes go below the end marker.
//! Invasion of New Phyrexia {X}{W}{U}
//! Battle — Siege, defense 6
//!
//! (As a Siege enters, choose an opponent to protect it. You and others can attack it. When it's
//! defeated, exile it, then cast it transformed.)
//! When this Siege enters, create X 2/2 white and blue Knight creature tokens with vigilance.
//!
//! Teferi Akosa of Zhalfir
//! Legendary Planeswalker — Teferi, loyalty 4
//!
//! +1: Draw two cards. Then discard two cards unless you discard a creature card.
//! −2: You get an emblem with "Knights you control get +1/+0 and have ward {1}."
//! −3: Tap any number of untapped creatures you control. When you do, shuffle target nonland
//! permanent an opponent controls with mana value X or less into its owner's library, where X is
//! the number of creatures tapped this way.
// End of the generated card header.
// Provisional (proof, oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static KNIGHT: CardDef = Token::KnightToken.keywords(Keywords::VIGILANCE).card();

const KNIGHTS_YOU_CONTROL: Objects = permanents(Filter::All(&[
    Filter::Subtype(Subtype::Knight),
    Filter::Whose(&Players::You),
]));

pub static EMBLEM: CardDef = card(
    "Teferi Akosa of Zhalfir Emblem",
    &[Face::EMPTY
        .abilities(&[
            Ability::static_ability(&LayerSpec {
                affected: KNIGHTS_YOU_CONTROL,
                condition: None,
                modifications: &[Modification::ModifyPt(1, 0)],
            }),
            Ability::static_ability(&LayerSpec {
                affected: KNIGHTS_YOU_CONTROL,
                condition: None,
                modifications: &[Modification::grant(0)],
            })
            .in_paragraph_before(),
        ])
        .grants(&[Ability::ward(Cost::mana(mana("{1}")))])],
);

pub static CARD: CardDef = card_with_shape(
    Card::InvasionOfNewPhyrexia,
    PrintedShape::InvasionOfNewPhyrexia,
    &[
        Printed::InvasionOfNewPhyrexia.abilities(&[
            Ability::siege(),
            when_enters(&create_tokens_arriving(
                you(),
                &KNIGHT,
                Amount::X,
                Arrival::NONE,
            )),
        ]),
        Printed::TeferiAkosaOfZhalfir.abilities(&[
            Ability::loyalty(1).effect(&sequence(&[
                draw(you(), 2),
                unless(
                    &discard(you(), 2),
                    you(),
                    Cost::part(&CostPart::discard(creature())),
                ),
            ])),
            Ability::loyalty(-2).effect(&get_emblem(you(), &EMBLEM)),
            Ability::loyalty(-3).effect(&sequence(&[
                choose_any_number(
                    you(),
                    permanents(Filter::All(&[
                        creature(),
                        yours(),
                        Filter::Not(&Filter::Tapped),
                    ])),
                    Prompt::new(Purpose::Choose),
                ),
                Effect::Tap(those()),
                Effect::Reflexive {
                    condition: None,
                    ability: AbilityIx::new(3),
                    carrying: Some(&Amount::ThatMany),
                    object: None,
                },
            ])),
            Ability::triggered(&Trigger::REFLEXIVE)
                .target(&TargetSpec::permanent(Filter::All(&[
                    Filter::Not(&land()),
                    Filter::Whose(&Players::EachOpponent),
                    Filter::stat(
                        Stat::ManaValue,
                        Comparison::AtMost,
                        StatValue::Amount(&Amount::Carried),
                    ),
                ])))
                .effect(&shuffle_into(Players::OwnerOf(target()), target())),
        ]),
    ],
)
.creating(&[&KNIGHT, &EMBLEM]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const TEFERI: &str = "Teferi Akosa of Zhalfir";
    const KNIGHT: &str = "Knight Token";

    const BOARD: &[Permanent] = &[
        Permanent::new(Card::InvasionOfNewPhyrexia)
            .transformed()
            .counters(CounterKind::Loyalty, 4),
        Permanent::token(KNIGHT),
    ];

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("Teferi's emblem gives a Knight ward {1}, which counters an unpaid spell")
            .permanents(P0, BOARD)
            .battlefield(P1, &[Card::Island; 3])
            .hand(P1, &[Prop::Removal])
            .actions(&[
                ME.activates(TEFERI, 1), // −2
                Resolve,
                ME.token_pt(KNIGHT, 3, 2),
                advance_to(1, TurnStep::BeginningOfCombat),
                ME.passes(),
                THEM.casts(Prop::Removal),
                THEM.targets(KNIGHT),
                THEM.has(Zone::Graveyard, Prop::Removal, 1),
                ME.controls(KNIGHT, 1),
            ]),
        Scenario::new(
            "Teferi's -3 shuffles away a permanent with mana value up to the number tapped",
        )
        .permanents(P0, BOARD)
        .battlefield(P1, &[Prop::Artifact, Card::Island])
        .actions(&[
            ME.activates(TEFERI, 2), // −3
            Resolve,
            ME.picks_up_to(KNIGHT),
            THEM.controls(Prop::Artifact, 0),
        ]),
    ];
}
