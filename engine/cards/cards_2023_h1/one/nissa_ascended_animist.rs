// Generated from the card store by `just card header`: notes go below the end marker.
//! Nissa, Ascended Animist {3}{G}{G}{G/P}{G/P}
//! Legendary Planeswalker — Nissa, loyalty 7
//!
//! Compleated ({G/P} can be paid with {G} or 2 life. For each {G/P} paid with life, this
//! planeswalker enters with two fewer loyalty counters.)
//! +1: Create an X/X green Phyrexian Horror creature token, where X is Nissa's loyalty.
//! −1: Destroy target artifact or enchantment.
//! −7: Until end of turn, creatures you control get +1/+1 for each Forest you control and gain
//! trample.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::SizedTokens;

static PHYREXIAN_HORROR: CardDef = Token::PhyrexianHorrorTokenG
    .abilities(&[Ability::sized_by_x()])
    .card();
static SIZED_PHYREXIAN_HORROR: SizedTokens = SizedTokens {
    player: you(),
    token: &PHYREXIAN_HORROR,
    count: Amount::Fixed(1),
    size: Amount::Counters(Objects::This, CounterKind::Loyalty),
};

pub static CARD: CardDef = Printed::NissaAscendedAnimist
    .abilities(&[
        Ability::compleated(),
        Ability::activated(Cost::loyalty(1))
            .where_x()
            .effect(&Effect::CreateSizedTokens(&SIZED_PHYREXIAN_HORROR)),
        Ability::activated(Cost::loyalty(-1))
            .target(&TargetSpec::one(
                TargetKind::Permanent,
                Filter::AnyOf(&[
                    Filter::Types(Types::ARTIFACT),
                    Filter::Types(Types::ENCHANTMENT),
                ]),
            ))
            .effect(&destroy(target())),
        Ability::activated(Cost::loyalty(-7)).effect(&modify(
            permanents(Filter::All(&[
                Filter::Types(Types::CREATURE),
                Filter::Whose(&Players::You),
            ])),
            &[
                Modification::pt_by(
                    &Amount::Count(&permanents(Filter::All(&[
                        Filter::Subtype(Subtype::Forest),
                        Filter::Whose(&Players::You),
                    ]))),
                    &Amount::Count(&permanents(Filter::All(&[
                        Filter::Subtype(Subtype::Forest),
                        Filter::Whose(&Players::You),
                    ]))),
                    PtSigns::Plus,
                ),
                Modification::AddKeywords(Keywords::TRAMPLE),
            ],
            Duration::EndOfTurn,
        )),
    ])
    .card()
    .creating(&[&PHYREXIAN_HORROR]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
