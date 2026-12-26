// Generated from the card store by `just card header`: notes go below the end marker.
//! Kianne, Dean of Substance {2}{G}
//! Legendary Creature — Elf Druid, 2/2
//!
//! {T}: Exile the top card of your library. If it's a land card, put it into your hand. Otherwise,
//! put a study counter on it.
//! {4}{G}: Create a 0/0 green and blue Fractal creature token. Put a +1/+1 counter on it for each
//! different mana value among nonland cards you own in exile with study counters on them.
//!
//! Imbraham, Dean of Theory {2}{U}{U}
//! Legendary Creature — Bird Wizard, 3/3
//!
//! Flying
//! {X}{U}{U}, {T}: Exile the top X cards of your library and put a study counter on each of them.
//! Then you may put a card you own in exile with a study counter on it into your hand.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Kianne, Dean of Substance // Imbraham, Dean of Theory
static FRACTAL: CardDef = Token::FractalToken.card();

/// "Cards you own in exile with study counters on them."
const STUDIED: Filter = Filter::WithCounter(Some(CounterKind::Study));

const STUDIED_NONLANDS: Objects = Objects::All {
    zone: Zone::Exile,
    filter: Filter::All(&[
        Filter::Not(&land()),
        STUDIED,
        Filter::Owned(&Players::You),
    ]),
};

pub static CARD: CardDef = card_with_shape(
    Card::KianneDeanOfSubstance,
    PrintedShape::KianneDeanOfSubstance,
    &[
        Printed::KianneDeanOfSubstance
            .abilities(&[
                Ability::activated(Cost::TAP).effect(&sequence(&[
                    exile(top_of_library(&Players::You, 1)),
                    if_else(
                        Condition::Is(those(), land()),
                        &return_to_hand(those()),
                        &add_counters(those(), CounterKind::Study, 1),
                    ),
                ])),
                Ability::activated(Cost::mana(mana("{4}{G}"))).effect(&sequence(&[
                    create_tokens(you(), &FRACTAL, 1),
                    Effect::AddCounters {
                        objects: those(),
                        kind: CounterKind::PlusOne,
                        count: Amount::Distinct(Quality::ManaValue, &STUDIED_NONLANDS),
                    },
                ])),
            ]),
        Printed::ImbrahamDeanOfTheory
            .keywords(Keywords::FLYING)
            .abilities(&[Ability::activated(Cost::of(mana("{X}{U}{U}"), &[CostPart::TAP]))
                .effect(&sequence(&[
                    exile(top_of_library_amount(&Players::You, &Amount::X)),
                    add_counters(those(), CounterKind::Study, 1),
                    may_choose(
                        you(),
                        Objects::All {
                            zone: Zone::Exile,
                            filter: Filter::All(&[STUDIED, Filter::Owned(&Players::You)]),
                        },
                        Prompt::new(Purpose::Look)
                            .most(1)
                            .places(Place::Hand, Place::None),
                    ),
                    if_then(Condition::Did, &return_to_hand(those())),
                ]))]),
    ],
)
.creating(&[&FRACTAL]);
