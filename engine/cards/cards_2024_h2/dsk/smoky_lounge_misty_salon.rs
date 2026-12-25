// Generated from the card store by `just card header`: notes go below the end marker.
//! Smoky Lounge {2}{R}
//! Enchantment — Room
//!
//! At the beginning of your first main phase, add {R}{R}. Spend this mana only to cast Room spells
//! and unlock doors.
//! (You may cast either half. That door unlocks on the battlefield. As a sorcery, you may pay the
//! mana cost of a locked door to unlock it.)
//!
//! Misty Salon {3}{U}
//! Enchantment — Room
//!
//! When you unlock this door, create an X/X blue Spirit creature token with flying, where X is the
//! number of unlocked doors among Rooms you control.
//! (You may cast either half. That door unlocks on the battlefield. As a sorcery, you may pay the
//! mana cost of a locked door to unlock it.)
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const ROOMS_YOU_CONTROL: Objects =
    permanents(Filter::All(&[Filter::Subtype(Subtype::Room), yours()]));

static ROOM_SPELLS_AND_DOORS: ManaRestriction = ManaRestriction {
    cast: Filter::Subtype(Subtype::Room),
    from: ZoneSet::ALL,
    also: AlsoPays::SpecialActions(ActionSet::UNLOCK_DOOR),
    rider: None,
};

static SPIRIT: CardDef = Token::SpiritTokenUXX
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::sized_by_x()])
    .card();

static SIZED_SPIRIT: SizedTokens = SizedTokens {
    player: Players::You,
    token: &SPIRIT,
    count: Amount::Fixed(1),
    size: Amount::UnlockedDoors(&ROOMS_YOU_CONTROL),
};

pub static CARD: CardDef = room(&doors(
    Card::SmokyLoungeMistySalon,
    &halves(
        Printed::SmokyLounge.abilities(&[Ability::triggered(&Trigger::step(
            TurnStep::PrecombatMain,
            Players::You,
        ))
        .effect(&add_restricted_mana_of_kind(
            you(),
            ManaColor::Red,
            Amount::Fixed(2),
            &ROOM_SPELLS_AND_DOORS,
        ))]),
        Printed::MistySalon.abilities(&[when_unlocked(&Effect::CreateSizedTokens(&SIZED_SPIRIT))]),
    ),
))
.creating(&[&SPIRIT]);
