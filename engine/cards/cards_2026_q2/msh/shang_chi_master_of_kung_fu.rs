// Generated from the card store by `just card header`: notes go below the end marker.
//! Shang-Chi, Master of Kung Fu {1}{G}
//! Legendary Creature — Human Warrior Hero, 2/2
//!
//! You may activate abilities of creatures you control as though those creatures had haste.
//! {T}: Add two mana of any one color. Spend this mana only to activate abilities of creature
//! sources.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static AS_THOUGH_HASTY: RuleChange = RuleChange {
    players: Players::You,
    what: Governed::OfPermanents {
        permanents: Objects::All {
            zone: Zone::Battlefield,
            filter: creature_you_control(),
        },
        rule: PermanentRule::ActivateAsThoughHasty,
    },
    when: When::AsUsual,
};
const CREATURE_ABILITIES: ManaRestriction = ManaRestriction {
    cast: Filter::AnyOf(&[]),
    from: ZoneSet::ALL,
    also: AlsoPays::AbilitiesOfSources(&Filter::Types(Types::CREATURE)),
    rider: None,
};
pub static CARD: CardDef = Printed::ShangChiMasterOfKungFu
    .abilities(&[
        Ability::rule_change(&AS_THOUGH_HASTY),
        Ability::tap_for_mana(ManaSet::any_color(2)).spent_only(&CREATURE_ABILITIES),
    ])
    .card();
