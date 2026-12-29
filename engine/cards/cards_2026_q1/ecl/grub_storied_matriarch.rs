// Generated from the card store by `just card header`: notes go below the end marker.
//! Grub, Storied Matriarch {2}{B}
//! Legendary Creature — Goblin Warlock, 2/1
//!
//! Menace
//! Whenever this creature enters or transforms into Grub, Storied Matriarch, return up to one
//! target Goblin card from your graveyard to your hand.
//! At the beginning of your first main phase, you may pay {R}. If you do, transform Grub.
//!
//! Grub, Notorious Auntie
//! Legendary Creature — Goblin Warrior, 2/1
//!
//! Menace
//! Whenever Grub attacks, you may blight 1. If you do, create a tapped and attacking token that's a
//! copy of the blighted creature, except it has "At the beginning of the end step, sacrifice this
//! token."
//! At the beginning of your first main phase, you may pay {B}. If you do, transform Grub.
// End of the generated card header.

// Provisional (oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const ARRIVAL: Arrival = Arrival::attacking(Players::EachOpponent);

const BLIGHT_AND_COPY: Effect = sequence(&[
    may(
        you(),
        &Effect::Keyword(&KeywordEffect::Blight {
            player: Players::You,
            count: Amount::Fixed(1),
        }),
    ),
    if_then(
        if_you_do(),
        &create_copies_arriving(
            you(),
            Objects::Those,
            Amount::Fixed(1),
            Some(ExceptIx::new(0)),
            &ARRIVAL,
        ),
    ),
]);

pub static CARD: CardDef =
    card_with_shape(
        Card::GrubStoriedMatriarch,
        PrintedShape::GrubStoriedMatriarch,
        &[
            Printed::GrubStoriedMatriarch
                .keywords(Keywords::MENACE)
                .abilities(&[
                    Ability::triggered(&Trigger::of(
                        TriggerEvent::EntersOrTransformsInto,
                        vellum_card::Subject::This,
                    ))
                    .target(&TargetSpec::up_to(
                        1,
                        TargetKind::GraveyardCard,
                        Filter::All(&[Filter::Subtype(Subtype::Goblin), yours()]),
                    ))
                    .effect(&return_to_hand(target())),
                    Ability::triggered(&Trigger::step(TurnStep::PrecombatMain, Players::You))
                        .effect(&sequence(&[
                            may_pay(you(), mana("{R}")),
                            if_then(if_you_do(), &transform(this())),
                        ])),
                ])
                .wordings(&[Wording::of(1).refers(&[(1, Reference::Name)])]),
            Printed::GrubNotoriousAuntie
                .keywords(Keywords::MENACE)
                .excepts(&[CopyException(&[CopyChange::Has(GrantIx::new(0))])])
                .abilities(&[
                    Ability::triggered(&Trigger::ATTACKS).effect(&BLIGHT_AND_COPY),
                    Ability::triggered(&Trigger::step(TurnStep::PrecombatMain, Players::You))
                        .effect(&sequence(&[
                            may_pay(you(), mana("{B}")),
                            if_then(if_you_do(), &transform(this())),
                        ])),
                ])
                .grants(&[
                    Ability::triggered(&Trigger::step(TurnStep::End, Players::EachPlayer))
                        .effect(&sacrifice(this())),
                ])
                .wordings(&[
                    Wording::of(0).refers(&[(1, Reference::Name)]),
                    Wording::of(1).refers(&[(1, Reference::Name)]),
                ]),
        ],
    );

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
