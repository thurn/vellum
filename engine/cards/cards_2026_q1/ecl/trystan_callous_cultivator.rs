// Generated from the card store by `just card header`: notes go below the end marker.
//! Trystan, Callous Cultivator {2}{G}
//! Legendary Creature — Elf Druid, 3/4
//!
//! Deathtouch
//! Whenever this creature enters or transforms into Trystan, Callous Cultivator, mill three cards.
//! Then if there is an Elf card in your graveyard, you gain 2 life.
//! At the beginning of your first main phase, you may pay {B}. If you do, transform Trystan.
//!
//! Trystan, Penitent Culler
//! Legendary Creature — Elf Warlock, 3/4
//!
//! Deathtouch
//! Whenever this creature transforms into Trystan, Penitent Culler, mill three cards, then you may
//! exile an Elf card from your graveyard. If you do, each opponent loses 2 life.
//! At the beginning of your first main phase, you may pay {G}. If you do, transform Trystan.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
static JOINED_EFFECT_0: Effect = sequence(&[
    mill(you(), 3),
    if_then(
        Condition::Compare(
            Amount::Count(&cards_in(
                Zone::Graveyard,
                &Players::You,
                Filter::Subtype(Subtype::Elf),
            )),
            Comparison::AtLeast,
            Amount::Fixed(1),
        ),
        &gain_life(you(), 2),
    ),
]);

pub static CARD: CardDef =
    card_with_shape(
        Card::TrystanCallousCultivator,
        PrintedShape::TrystanCallousCultivator,
        &[
            Printed::TrystanCallousCultivator
                .keywords(Keywords::DEATHTOUCH)
                .abilities(&[
                    Ability::triggered(&Trigger::of(
                        TriggerEvent::EntersOrTransformsInto,
                        vellum_card::Subject::This,
                    ))
                    .effect(&JOINED_EFFECT_0),
                    Ability::triggered(&Trigger::step(TurnStep::PrecombatMain, Players::You))
                        .effect(&sequence(&[
                            may_pay(you(), mana("{B}")),
                            if_then(if_you_do(), &transform(this())),
                        ])),
                ])
                .wordings(&[Wording::of(0)
                    .joined(&[Join::StopThen])
                    .refers(&[(1, Reference::Name)])]),
            Printed::TrystanPenitentCuller
                .keywords(Keywords::DEATHTOUCH)
                .abilities(&[
                    Ability::triggered(&Trigger::of(
                        TriggerEvent::Transforms,
                        vellum_card::Subject::This,
                    ))
                    .effect(&sequence(&[
                        mill(you(), 3),
                        sequence(&[
                            may_choose(
                                you(),
                                cards_in(Zone::Graveyard, &you(), Filter::Subtype(Subtype::Elf)),
                                Prompt::new(Purpose::Choose).most(1),
                            ),
                            exile(those()),
                        ]),
                        if_then(Condition::Did, &lose_life(each_opponent(), 2)),
                    ])),
                    Ability::triggered(&Trigger::step(TurnStep::PrecombatMain, Players::You))
                        .effect(&sequence(&[
                            may_pay(you(), mana("{G}")),
                            if_then(if_you_do(), &transform(this())),
                        ])),
                ])
                .wordings(&[Wording::of(0)
                    .joined(&[Join::Then, Join::Stop])
                    .refers(&[(1, Reference::Name)])]),
        ],
    );

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
