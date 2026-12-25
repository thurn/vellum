// Generated from the card store by `just card header`: notes go below the end marker.
//! Armored Scrapgorger {1}{G}
//! Creature — Phyrexian Beast, 0/3
//!
//! This creature gets +3/+0 as long as it has three or more oil counters on it.
//! {T}: Add one mana of any color.
//! Whenever this creature becomes tapped, exile target card from a graveyard and put an oil counter
//! on this creature.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::ArmoredScrapgorger
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::This,
            condition: Some(Condition::Compare(
                Amount::Counters(Objects::This, CounterKind::Oil),
                Comparison::AtLeast,
                Amount::Fixed(3),
            )),
            modifications: &[Modification::ModifyPt(3, 0)],
        }),
        Ability::tap_for_mana(ManaSet::any_color(1)),
        Ability::triggered(&Trigger::BECOMES_TAPPED)
            .target(&TargetSpec::one(TargetKind::GraveyardCard, Filter::Any))
            .effect(&sequence(&[
                exile(target()),
                add_counters(this(), CounterKind::Oil, 1),
            ])),
    ])
    .wordings(&[
        Wording::of(0).refers(&[(1, Reference::It), (2, Reference::It)]),
        Wording::of(2)
            .joined(&[Join::And])
            .refers(&[(1, Reference::Name)]),
    ])
    .card();
