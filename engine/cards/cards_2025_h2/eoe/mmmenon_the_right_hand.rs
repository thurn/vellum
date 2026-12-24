// Generated from the card store by `just card header`: notes go below the end marker.
//! Mm'menon, the Right Hand {3}{U}{U}
//! Legendary Creature — Jellyfish Advisor, 3/4
//!
//! Flying
//! You may look at the top card of your library any time.
//! You may cast artifact spells from the top of your library.
//! Artifacts you control have "{T}: Add {U}. Spend this mana only to cast a spell from anywhere
//! other than your hand."
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "Spend this mana only to cast a spell from anywhere other than your hand."
static FROM_OUTSIDE_THE_HAND: ManaRestriction = ManaRestriction {
    cast: Filter::Any,
    from: ZoneSet::OUTSIDE_HAND,
    also: AlsoPays::Nothing,
    rider: None,
};

pub static CARD: CardDef = Printed::MmmenonTheRightHand
    .keywords(Keywords::FLYING)
    .abilities(&[
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::Player(PlayerRules::LOOK_AT_TOP_OF_LIBRARY),
            when: When::AsUsual,
        }),
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::CastFromLibraryTop {
                spells: Filter::Types(Types::ARTIFACT),
                pay_life: false,
            },
            when: When::AsUsual,
        }),
        Ability::static_ability(&LayerSpec {
            affected: permanents(Filter::All(&[Filter::Types(Types::ARTIFACT), yours()])),
            condition: None,
            modifications: &[Modification::grant(0)],
        }),
    ])
    .grants(&[
        Ability::tap_for_mana(ManaSet::one(ManaColor::Blue)).spent_only(&FROM_OUTSIDE_THE_HAND)
    ])
    .card();
