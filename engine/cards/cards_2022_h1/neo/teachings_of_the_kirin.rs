// Generated from the card store by `just card header`: notes go below the end marker.
//! Teachings of the Kirin {1}{G}
//! Enchantment — Saga
//!
//! (As this Saga enters and after your draw step, add a lore counter.)
//! I — Mill three cards. Create a 1/1 colorless Spirit creature token.
//! II — Put a +1/+1 counter on target creature you control.
//! III — Exile this Saga, then return it to the battlefield transformed under your control.
//!
//! Kirin-Touched Orochi
//! Enchantment Creature — Snake Monk, 1/1
//!
//! Whenever this creature attacks, choose one —
//! • Exile target creature card from a graveyard. When you do, create a 1/1 colorless Spirit
//! creature token.
//! • Exile target noncreature card from a graveyard. When you do, put a +1/+1 counter on target
//! creature you control.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static SPIRIT: CardDef = Token::SpiritTokenC11.card();

static CHOOSE: Modal = Modal::choose(
    ModeCount::exactly(1),
    &[
        Mode::new(
            &sequence(&[exile(target()), reflexive_always(1)]),
            &[TargetSpec::graveyard_card(creature())],
        ),
        Mode::new(
            &sequence(&[exile(target()), reflexive_always(2)]),
            &[TargetSpec::graveyard_card(noncreature())],
        ),
    ],
);

pub static CARD: CardDef = card_with_shape(
    Card::TeachingsOfTheKirin,
    PrintedShape::TeachingsOfTheKirin,
    &[
        Printed::TeachingsOfTheKirin.abilities(&[
            Ability::chapter(1).effect(&sequence(&[
                mill(you(), 3),
                create_tokens(you(), &SPIRIT, 1),
            ])),
            Ability::chapter(2)
                .target(&TargetSpec::permanent(Filter::All(&[creature(), yours()])))
                .effect(&add_counters(target(), CounterKind::PlusOne, 1)),
            Ability::chapter(3).effect(&sequence(&[
                exile(this()),
                return_transformed_under(those(), you()),
            ])),
        ]),
        Printed::KirinTouchedOrochi.abilities(&[
            Ability::triggered(&Trigger::ATTACKS).choosing(&CHOOSE),
            Ability::triggered(&Trigger::REFLEXIVE).effect(&create_tokens(you(), &SPIRIT, 1)),
            Ability::triggered(&Trigger::REFLEXIVE)
                .target(&TargetSpec::permanent(Filter::All(&[creature(), yours()])))
                .effect(&add_counters(target(), CounterKind::PlusOne, 1)),
        ]),
    ],
)
.creating(&[&SPIRIT]);
