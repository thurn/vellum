// Generated from the card store by `just card header`: notes go below the end marker.
//! Riftmarked Knight {1}{W}{W}
//! Creature — Human Rebel Knight, 2/2
//!
//! Protection from black; flanking (Whenever a creature without flanking blocks this creature, the
//! blocking creature gets -1/-1 until end of turn.)
//! Suspend 3—{1}{W}{W}
//! When the last time counter is removed from this card while it's exiled, create a 2/2 black
//! Knight creature token with flanking, protection from white, and haste.
// End of the generated card header.
// Provisional (proof, oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::ZoneSet;

static KNIGHT: CardDef = Token::KnightToken
    .keywords(Keywords::HASTE.union(Keywords::FLANKING))
    .abilities(&[
        Ability::flanking(),
        Ability::static_ability(&LayerSpec {
            affected: this(),
            condition: None,
            modifications: &[Modification::AddProtection(Protection::Colors(
                Colors::WHITE,
            ))],
        }),
    ])
    .card();

pub static CARD: CardDef = Printed::RiftmarkedKnight
    .keywords(Keywords::FLANKING)
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: this(),
            condition: None,
            modifications: &[Modification::AddProtection(Protection::Colors(
                Colors::BLACK,
            ))],
        }),
        Ability::flanking(),
        Ability::suspend(3, mana("{1}{W}{W}")),
        SUSPEND_UPKEEP,
        SUSPEND_CAST,
        Ability::triggered(&Trigger::last_counter_removed(CounterKind::Time))
            .in_zones(ZoneSet::of(Zone::Exile))
            .effect(&create_tokens(you(), &KNIGHT, 1)),
    ])
    .card()
    .creating(&[&KNIGHT]);
