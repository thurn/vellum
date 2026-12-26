// Generated from the card store by `just card header`: notes go below the end marker.
//! Scheming Fence {W}{U}
//! Creature — Human Citizen, 2/3
//!
//! As this creature enters, you may choose a nonland permanent.
//! Activated abilities of the chosen permanent can't be activated.
//! This creature has all activated abilities of the chosen permanent except for loyalty abilities.
//! You may spend mana as though it were mana of any color to activate those abilities.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static LENT: Lent = Lent {
    from: LentFrom::ChosenPermanent,
    which: Lends::NonloyaltyAnyColor,
};

pub static CARD: CardDef = Printed::SchemingFence
    .abilities(&[
        Ability::replacing(&Replacement::this_enters(Rewrite::ChoosePermanent {
            among: &nonland(),
            optional: true,
        })),
        Ability::rule_change(&RuleChange {
            players: Players::EachPlayer,
            what: Governed::ActivateAbilities {
                sources: AbilitySources::ChosenPermanent,
                mana_abilities: true,
            },
            when: When::Never,
        }),
        Ability::static_ability(&LayerSpec {
            affected: this(),
            condition: None,
            modifications: &[Modification::Lend(&LENT)],
        }),
    ])
    .card();
