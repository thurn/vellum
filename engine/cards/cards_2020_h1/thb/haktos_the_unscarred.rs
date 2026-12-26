// Generated from the card store by `just card header`: notes go below the end marker.
//! Haktos the Unscarred {R}{R}{W}{W}
//! Legendary Creature — Human Warrior, 6/1
//!
//! Haktos attacks each combat if able.
//! As Haktos enters, choose 2, 3, or 4 at random.
//! Haktos has protection from each mana value other than the chosen number.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static OTHER_THAN_CHOSEN_MV: Filter = Filter::Not(&Filter::ChosenNumberIs(&[Stat::ManaValue]));

pub static CARD: CardDef = Printed::HaktosTheUnscarred
    .abilities(&[
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::MustAttack(Objects::This),
            when: When::AsUsual,
        }),
        Ability::replacing(&Replacement::choose_random_number_as_enters(2, 4)),
        Ability::static_ability(&LayerSpec {
            affected: Objects::This,
            condition: None,
            modifications: &[Modification::AddProtection(Protection::From(
                &OTHER_THAN_CHOSEN_MV,
            ))],
        }),
    ])
    .card();
