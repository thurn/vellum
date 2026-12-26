// Generated from the card store by `just card header`: notes go below the end marker.
//! Life of Toshiro Umezawa {1}{B}
//! Enchantment — Saga
//!
//! (As this Saga enters and after your draw step, add a lore counter.)
//! I, II — Choose one —
//! • Target creature gets +2/+2 until end of turn.
//! • Target creature gets -1/-1 until end of turn.
//! • You gain 2 life.
//! III — Exile this Saga, then return it to the battlefield transformed under your control.
//!
//! Memory of Toshiro
//! Enchantment Creature — Human Samurai, 2/3
//!
//! {T}, Pay 1 life: Add {B}. Spend this mana only to cast an instant or sorcery spell.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static CHOOSE: Modal = Modal::choose(
    ModeCount::exactly(1),
    &[
        Mode::new(
            &modify(
                target(),
                &[Modification::ModifyPt(2, 2)],
                Duration::EndOfTurn,
            ),
            &[TargetSpec::creature()],
        ),
        Mode::new(
            &modify(
                target(),
                &[Modification::ModifyPt(-1, -1)],
                Duration::EndOfTurn,
            ),
            &[TargetSpec::creature()],
        ),
        Mode::new(&gain_life(you(), 2), &[]),
    ],
);

static SPELLS: ManaRestriction = ManaRestriction {
    cast: instant_or_sorcery(),
    from: ZoneSet::ALL,
    also: AlsoPays::Nothing,
    rider: None,
};

pub static CARD: CardDef = card_with_shape(
    Card::LifeOfToshiroUmezawa,
    PrintedShape::LifeOfToshiroUmezawa,
    &[
        Printed::LifeOfToshiroUmezawa.abilities(&[
            Ability::chapters::<1, 2>().choosing(&CHOOSE),
            Ability::chapter(3).effect(&sequence(&[
                exile(this()),
                return_transformed_under(those(), you()),
            ])),
        ]),
        Printed::MemoryOfToshiro.abilities(&[Ability::mana(
            Cost::of_parts(&[CostPart::TAP, CostPart::Life(1)]),
            ManaSet::one(ManaColor::Black),
        )
        .spent_only(&SPELLS)]),
    ],
);
