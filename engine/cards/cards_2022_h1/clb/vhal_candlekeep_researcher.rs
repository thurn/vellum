// Generated from the card store by `just card header`: notes go below the end marker.
//! Vhal, Candlekeep Researcher {3}{U}
//! Legendary Creature — Human Wizard, 2/3
//!
//! Vigilance
//! {T}: Add an amount of {C} equal to Vhal's toughness. This mana can't be spent to cast spells
//! from your hand.
//! Choose a Background (You can have a Background as a second commander.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "This mana can't be spent to cast spells from your hand.": it pays for a spell cast from any
/// other zone, and for any other cost.
static NOT_FROM_THE_HAND: ManaRestriction = ManaRestriction {
    cast: Filter::Any,
    from: ZoneSet::OUTSIDE_HAND,
    also: AlsoPays::Everything,
    rider: None,
};

pub static CARD: CardDef = Printed::VhalCandlekeepResearcher
    .keywords(Keywords::VIGILANCE)
    .abilities(&[
        Ability::mana_of(
            Cost::TAP,
            &[Term::counted(
                ManaColor::Colorless,
                Amount::Toughness(Objects::This),
            )],
        )
        .spent_only(&NOT_FROM_THE_HAND),
        Ability::commander_keyword(CommanderKeyword::ChooseABackground),
    ])
    .card();
