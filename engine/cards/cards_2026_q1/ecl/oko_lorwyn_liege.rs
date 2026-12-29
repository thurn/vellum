// Generated from the card store by `just card header`: notes go below the end marker.
//! Oko, Lorwyn Liege {2}{U}
//! Legendary Planeswalker — Oko, loyalty 3
//!
//! At the beginning of your first main phase, you may pay {G}. If you do, transform Oko.
//! +2: Up to one target creature gains all creature types. (This effect doesn't end.)
//! +1: Target creature gets -2/-0 until your next turn.
//!
//! Oko, Shadowmoor Scion
//! Legendary Planeswalker — Oko, loyalty 3
//!
//! At the beginning of your first main phase, you may pay {U}. If you do, transform Oko.
//! −1: Mill three cards. You may put a permanent card from among them into your hand.
//! −3: Create two 3/3 green Elk creature tokens.
//! −6: Choose a creature type. You get an emblem with "Creatures you control of the chosen type get
//! +3/+3 and have vigilance and hexproof."
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Oko, Lorwyn Liege // Oko, Shadowmoor Scion
static ELK: CardDef = Token::ElkToken.card();
pub static EMBLEM: CardDef = card(
    "Oko, Lorwyn Liege // Oko, Shadowmoor Scion Emblem",
    &[Face::EMPTY.abilities(&[Ability::static_ability(&LayerSpec {
        affected: permanents(Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::Whose(&Players::You),
            Filter::Chosen(ChosenKind::CreatureType),
        ])),
        condition: None,
        modifications: &[
            Modification::ModifyPt(3, 3),
            Modification::AddKeywords(Keywords::VIGILANCE.union(Keywords::HEXPROOF)),
        ],
    })])],
);

pub static CARD: CardDef = card_with_shape(
    Card::OkoLorwynLiege,
    PrintedShape::OkoLorwynLiege,
    &[
        Printed::OkoLorwynLiege.abilities(&[
            Ability::triggered(&Trigger::step(TurnStep::PrecombatMain, Players::You)).effect(
                &sequence(&[
                    may_pay(you(), mana("{G}")),
                    if_then(if_you_do(), &transform(this())),
                ]),
            ),
            Ability::activated(Cost::loyalty(2))
                .target(&TargetSpec::up_to_one(
                    TargetKind::Permanent,
                    Filter::Types(Types::CREATURE),
                ))
                .effect(&modify(
                    target(),
                    &[Modification::AddEveryCreatureType],
                    Duration::Indefinite,
                )),
            Ability::activated(Cost::loyalty(1))
                .target(&TargetSpec::creature())
                .effect(&modify(
                    target(),
                    &[Modification::ModifyPt(-2, 0)],
                    Duration::UntilYourNextTurn,
                )),
        ]),
        Printed::OkoShadowmoorScion
            .abilities(&[
                Ability::triggered(&Trigger::step(TurnStep::PrecombatMain, Players::You)).effect(
                    &sequence(&[
                        may_pay(you(), mana("{U}")),
                        if_then(if_you_do(), &transform(this())),
                    ]),
                ),
                Ability::activated(Cost::loyalty(-1)).effect(&sequence(&[
                    mill(you(), 3),
                    may_choose(
                        you(),
                        Objects::Matching(&those(), Filter::Types(Types::PERMANENT)),
                        Prompt::new(Purpose::Look)
                            .most(1)
                            .places(Place::Hand, Place::None),
                    ),
                    return_to_hand(those()),
                ])),
                Ability::activated(Cost::loyalty(-3)).effect(&create_tokens(you(), &ELK, 2)),
                Ability::activated(Cost::loyalty(-6)).effect(&sequence(&[
                    choose_value(you(), ChosenKind::CreatureType),
                    get_emblem(you(), &EMBLEM),
                ])),
            ])
            .wordings(&[Wording::of(3).says_you_at(&[1]).joined(&[Join::Stop])]),
    ],
)
.creating(&[&ELK, &EMBLEM]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
