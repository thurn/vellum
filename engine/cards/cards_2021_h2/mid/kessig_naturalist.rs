// Generated from the card store by `just card header`: notes go below the end marker.
//! Kessig Naturalist {R}{G}
//! Creature — Human Werewolf, 2/2
//!
//! Whenever this creature attacks, add {R} or {G}. Until end of turn, you don't lose this mana as
//! steps and phases end.
//! Daybound (If a player casts no spells during their own turn, it becomes night next turn.)
//!
//! Lord of the Ulvenwald
//! Creature — Werewolf, 3/3
//!
//! Other Wolves and Werewolves you control get +1/+1.
//! Whenever this creature attacks, add {R} or {G}. Until end of turn, you don't lose this mana as
//! steps and phases end.
//! Nightbound (If a player casts at least two spells during their own turn, it becomes day next
//! turn.)
// End of the generated card header.
// Provisional (proof, oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const fn kept(color: ManaColor) -> Effect {
    Effect::Mana(ManaGain::Kept {
        player: Players::You,
        color,
        amount: Amount::Fixed(1),
        until: Duration::EndOfTurn,
    })
}

const RED_OR_GREEN: Effect = one_of(&[kept(ManaColor::Red), kept(ManaColor::Green)]);

const ATTACK_MANA: Ability = Ability::triggered(&Trigger::ATTACKS).effect(&RED_OR_GREEN);

pub static CARD: CardDef = card_with_shape(
    Card::KessigNaturalist,
    PrintedShape::KessigNaturalist,
    &[
        Printed::KessigNaturalist.abilities(&[ATTACK_MANA, Ability::daybound()]),
        Printed::LordOfTheUlvenwald.abilities(&[
            Ability::static_ability(&LayerSpec {
                affected: Objects::Other(&permanents(Filter::All(&[
                    Filter::AnyOf(&[
                        Filter::Subtype(Subtype::Wolf),
                        Filter::Subtype(Subtype::Werewolf),
                    ]),
                    yours(),
                ]))),
                condition: None,
                modifications: &[Modification::ModifyPt(1, 1)],
            }),
            ATTACK_MANA,
            Ability::nightbound(),
        ]),
    ],
);
