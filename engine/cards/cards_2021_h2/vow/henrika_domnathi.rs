// Generated from the card store by `just card header`: notes go below the end marker.
//! Henrika Domnathi {2}{B}{B}
//! Legendary Creature — Vampire, 1/3
//!
//! Flying
//! At the beginning of combat on your turn, choose one that hasn't been chosen —
//! • Each player sacrifices a creature of their choice.
//! • You draw a card and you lose 1 life.
//! • Transform Henrika.
//!
//! Henrika, Infernal Seer
//! Legendary Creature — Vampire, 3/4
//!
//! Flying, deathtouch, lifelink
//! {1}{B}{B}: Each creature you control with flying, deathtouch, and/or lifelink gets +1/+0 until
//! end of turn.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = card_with_shape(
    Card::HenrikaDomnathi,
    PrintedShape::HenrikaDomnathi,
    &[
        Printed::HenrikaDomnathi
            .keywords(Keywords::FLYING)
            .abilities(&[Ability::triggered(&Trigger::step(
                TurnStep::BeginningOfCombat,
                Players::You,
            ))
            .choosing(&Modal::choose(
                ModeCount::ONE_UNCHOSEN,
                &[
                    Mode::new(
                        &sacrifice_chosen(each_player(), Filter::Types(Types::CREATURE), 1),
                        &[],
                    ),
                    Mode::new(&sequence(&[draw(you(), 1), lose_life(you(), 1)]), &[]),
                    Mode::new(&transform(this()), &[]),
                ],
            ))])
            .wordings(&[Wording::of(0).says_you_at(&[1]).joined(&[Join::And])]),
        Printed::HenrikaInfernalSeer
            .keywords(
                Keywords::DEATHTOUCH
                    .union(Keywords::FLYING)
                    .union(Keywords::LIFELINK),
            )
            .abilities(&[
                Ability::activated(Cost::mana(mana("{1}{B}{B}"))).effect(&modify(
                    permanents(Filter::All(&[
                        Filter::Types(Types::CREATURE),
                        Filter::Whose(&Players::You),
                        Filter::AnyOf(&[
                            Filter::Keywords(Keywords::FLYING),
                            Filter::Keywords(Keywords::DEATHTOUCH),
                            Filter::Keywords(Keywords::LIFELINK),
                        ]),
                    ])),
                    &[Modification::ModifyPt(1, 0)],
                    Duration::EndOfTurn,
                )),
            ]),
    ],
);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
