// Generated from the card store by `just card header`: notes go below the end marker.
//! Tovolar's Huntmaster {4}{G}{G}
//! Creature — Human Werewolf, 6/6
//!
//! When this creature enters, create two 2/2 green Wolf creature tokens.
//! Daybound (If a player casts no spells during their own turn, it becomes night next turn.)
//!
//! Tovolar's Packleader
//! Creature — Werewolf, 7/7
//!
//! Whenever this creature enters or attacks, create two 2/2 green Wolf creature tokens.
//! {2}{G}{G}: Another target Wolf or Werewolf you control fights target creature you don't control.
//! Nightbound (If a player casts at least two spells during their own turn, it becomes day next
//! turn.)
// End of the generated card header.
// Provisional (unread 4a1cb350ede6, proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Tovolar's Huntmaster // Tovolar's Packleader
static WOLF: CardDef = Token::WolfTokenG.card();
static PAIRED_EFFECT_1: Effect = create_tokens(you(), &WOLF, 2);

pub static CARD: CardDef = card_with_shape(
    Card::TovolarsHuntmaster,
    PrintedShape::TovolarsHuntmaster,
    &[
        Printed::TovolarsHuntmaster.abilities(&[
            when_enters(&create_tokens(you(), &WOLF, 2)),
            Ability::daybound(),
        ]),
        Printed::TovolarsPackleader.abilities(&[
            when_enters(&PAIRED_EFFECT_1),
            whenever_attacks(&PAIRED_EFFECT_1).in_paragraph_before(),
            Ability::activated(Cost::mana(mana("{2}{G}{G}")))
                .targeting(&[
                    TargetSpec::one(
                        TargetKind::Permanent,
                        Filter::AnyOf(&[
                            Filter::All(&[
                                Filter::Subtype(Subtype::Wolf),
                                Filter::Whose(&Players::You),
                            ]),
                            Filter::All(&[
                                Filter::Subtype(Subtype::Werewolf),
                                Filter::Whose(&Players::You),
                            ]),
                        ]),
                    )
                    .other(),
                    TargetSpec::one(
                        TargetKind::Permanent,
                        Filter::All(&[
                            Filter::Types(Types::CREATURE),
                            Filter::Not(&Filter::Whose(&Players::You)),
                        ]),
                    ),
                ])
                .effect(&fight(target(), nth_target(1))),
            Ability::nightbound(),
        ]),
    ],
)
.creating(&[&WOLF]);
