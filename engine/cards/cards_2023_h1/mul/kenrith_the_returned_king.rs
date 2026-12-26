// Generated from the card store by `just card header`: notes go below the end marker.
//! Kenrith, the Returned King {4}{W}
//! Legendary Creature — Human Noble, 5/5
//!
//! {R}: All creatures gain trample and haste until end of turn.
//! {1}{G}: Put a +1/+1 counter on target creature.
//! {2}{W}: Target player gains 5 life.
//! {3}{U}: Target player draws a card.
//! {4}{B}: Put target creature card from a graveyard onto the battlefield under its owner's
//! control.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::KenrithTheReturnedKing
    .abilities(&[
        Ability::activated(Cost::mana(mana("{R}"))).effect(&modify(
            permanents(Filter::Types(Types::CREATURE)),
            &[Modification::AddKeywords(
                Keywords::TRAMPLE.union(Keywords::HASTE),
            )],
            Duration::EndOfTurn,
        )),
        Ability::activated(Cost::mana(mana("{1}{G}")))
            .target(&TargetSpec::creature())
            .effect(&add_counters(target(), CounterKind::PlusOne, 1)),
        Ability::activated(Cost::mana(mana("{2}{W}")))
            .target(&TargetSpec::player())
            .effect(&gain_life(target_player(), 5)),
        Ability::activated(Cost::mana(mana("{3}{U}")))
            .target(&TargetSpec::player())
            .effect(&draw(target_player(), 1)),
        Ability::activated(Cost::mana(mana("{4}{B}")))
            .target(&TargetSpec::one(
                TargetKind::GraveyardCard,
                Filter::Types(Types::CREATURE),
            ))
            .effect(&return_to_battlefield(target())),
    ])
    .wordings(&[Wording::of(4).refers(&[(0, Reference::It)])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
