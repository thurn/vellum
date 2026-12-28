// Generated from the card store by `just card header`: notes go below the end marker.
//! Quicksilver Elemental {3}{U}{U}
//! Creature — Elemental, 3/4
//!
//! {U}: This creature gains all activated abilities of target creature until end of turn. (If any
//! of the abilities use that creature's name, use this creature's name instead.)
//! You may spend blue mana as though it were mana of any color to pay the activation costs of this
//! creature's abilities.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "All activated abilities of target creature."
const ITS_ABILITIES: Modification = Modification::Lend(&Lent {
    from: LentFrom::TARGET,
    which: Lends::Activated,
});

pub static CARD: CardDef = Printed::QuicksilverElemental
    .abilities(&[
        Ability::activated(Cost::mana(mana("{U}")))
            .target(&TargetSpec::creature())
            .effect(&modify(this(), &[ITS_ABILITIES], Duration::EndOfTurn)),
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::SpendColorAsAnyColor(ManaColor::Blue, Objects::This),
            when: When::AsUsual,
        }),
    ])
    .card();
