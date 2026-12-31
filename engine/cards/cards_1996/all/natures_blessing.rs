// Generated from the card store by `just card header`: notes go below the end marker.
//! Nature's Blessing {2}{G}{W}
//! Enchantment
//!
//! {G}{W}, Discard a card: Put a +1/+1 counter on target creature or that creature gains banding,
//! first strike, or trample. (This effect lasts indefinitely. Any creatures with banding, and up to
//! one without, can attack in a band. Bands are blocked as a group. If any creatures with banding a
//! player controls are blocking or being blocked by a creature, that player divides that creature's
//! combat damage, not its controller, among any of the creatures it's being blocked by or is
//! blocking.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::NaturesBlessing
    .abilities(&[
        Ability::activated(Cost::of(mana("{G}{W}"), &[CostPart::discard(Filter::Any)]))
            .target(&TargetSpec::creature())
            .effect(&one_of(&[
                add_counters(target(), CounterKind::PlusOne, 1),
                modify(
                    target(),
                    &[Modification::AddKeywords(Keywords::BANDING)],
                    Duration::Indefinite,
                ),
                modify(
                    target(),
                    &[Modification::AddKeywords(Keywords::FIRST_STRIKE)],
                    Duration::Indefinite,
                ),
                modify(
                    target(),
                    &[Modification::AddKeywords(Keywords::TRAMPLE)],
                    Duration::Indefinite,
                ),
            ])),
    ])
    .card();
