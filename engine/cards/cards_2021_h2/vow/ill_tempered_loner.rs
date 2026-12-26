// Generated from the card store by `just card header`: notes go below the end marker.
//! Ill-Tempered Loner {2}{R}{R}
//! Creature — Human Werewolf, 3/3
//!
//! Whenever this creature is dealt damage, it deals that much damage to any target.
//! {1}{R}: This creature gets +2/+0 until end of turn.
//! Daybound (If a player casts no spells during their own turn, it becomes night next turn.)
//!
//! Howlpack Avenger
//! Creature — Werewolf, 4/4
//!
//! Whenever a permanent you control is dealt damage, this creature deals that much damage to any
//! target.
//! {1}{R}: This creature gets +2/+0 until end of turn.
//! Nightbound (If a player casts at least two spells during their own turn, it becomes day next
//! turn.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::SpecIx;

const YOUR_PERMANENT_HURT: Trigger = Trigger::is_dealt_damage(
    vellum_card::Subject::A(Filter::Whose(&Players::You)),
    false,
);

static THAT_MUCH: Effect = Effect::DealDamage {
    to: Recipients::target(SpecIx::new(0)),
    amount: Amount::Carried,
};

static PUMP: Effect = modify(
    this(),
    &[Modification::ModifyPt(2, 0)],
    Duration::EndOfTurn,
);

pub static CARD: CardDef = card_with_shape(
    Card::IllTemperedLoner,
    PrintedShape::IllTemperedLoner,
    &[
        Printed::IllTemperedLoner
            .abilities(&[
                Ability::triggered(&Trigger::IS_DEALT_DAMAGE)
                    .target(&TargetSpec::any_target())
                    .effect(&THAT_MUCH),
                Ability::activated(Cost::mana(mana("{1}{R}"))).effect(&PUMP),
                Ability::daybound(),
            ])
            .wordings(&[Wording::of(0).refers(&[(1, Reference::It)])]),
        Printed::HowlpackAvenger.abilities(&[
            Ability::triggered(&YOUR_PERMANENT_HURT)
                .target(&TargetSpec::any_target())
                .effect(&THAT_MUCH),
            Ability::activated(Cost::mana(mana("{1}{R}"))).effect(&PUMP),
            Ability::nightbound(),
        ]),
    ],
);
