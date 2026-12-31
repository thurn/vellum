// Generated from the card store by `just card header`: notes go below the end marker.
//! Dark Impostor {2}{B}
//! Creature — Vampire Assassin, 2/2
//!
//! {4}{B}{B}: Exile target creature and put a +1/+1 counter on this creature.
//! This creature has all activated abilities of all creature cards exiled with it.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static LENT: Lent = Lent {
    from: LentFrom::ExiledWithThis(Filter::Types(Types::CREATURE)),
    which: Lends::Activated,
};

pub static CARD: CardDef = Printed::DarkImpostor
    .abilities(&[
        Ability::activated(Cost::mana(mana("{4}{B}{B}")))
            .target(&TargetSpec::creature())
            .effect(&sequence(&[
                exile_linked(target()),
                add_counters(this(), CounterKind::PlusOne, 1),
            ])),
        Ability::static_ability(&LayerSpec {
            affected: this(),
            condition: None,
            modifications: &[Modification::Lend(&LENT)],
        }),
    ])
    .wordings(&[Wording::of(0).joined(&[Join::And])])
    .card();
