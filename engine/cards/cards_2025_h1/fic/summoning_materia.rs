// Generated from the card store by `just card header`: notes go below the end marker.
//! Summoning Materia {2}{G}
//! Artifact — Equipment
//!
//! You may look at the top card of your library any time.
//! As long as this Equipment is attached to a creature, you may cast creature spells from the top
//! of your library.
//! Equipped creature gets +2/+2 and has vigilance and "{T}: Add {G}."
//! Equip {2}
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::SummoningMateria
    .abilities(&[
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::Player(PlayerRules::LOOK_AT_TOP_OF_LIBRARY),
            when: When::AsUsual,
        }),
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::CastFromLibraryTop {
                spells: creature(),
                pay_life: false,
            },
            when: When::AsUsual,
        })
        .only_if(&Condition::Is(Objects::AttachedTo, creature())),
        Ability::static_ability(&LayerSpec {
            affected: Objects::AttachedTo,
            condition: None,
            modifications: &[
                Modification::ModifyPt(2, 2),
                Modification::AddKeywords(Keywords::VIGILANCE),
                Modification::grant(0),
            ],
        }),
        Ability::equip(mana("{2}")),
    ])
    .grants(&[Ability::tap_for_mana(ManaSet::one(ManaColor::Green))])
    .card();
