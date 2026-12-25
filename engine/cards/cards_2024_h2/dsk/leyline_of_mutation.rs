// Generated from the card store by `just card header`: notes go below the end marker.
//! Leyline of Mutation {2}{G}{G}
//! Enchantment
//!
//! If this card is in your opening hand, you may begin the game with it on the battlefield.
//! You may pay {W}{U}{B}{R}{G} rather than pay the mana cost for spells you cast.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static BEGIN_ON_BATTLEFIELD: PutOnto = PutOnto {
    objects: Objects::This,
    under: None,
    tapped: false,
    linked: false,
    attacking: None,
    counters: &[],
    changed: &[],
    attacking_if: None,
    counters_if: None,
};

pub static CARD: CardDef = Printed::LeylineOfMutation
    .abilities(&[
        Ability::opening_hand(&OpeningHand {
            only_if: None,
            action: &put_onto_battlefield(&BEGIN_ON_BATTLEFIELD),
        }),
        Ability::rule_change(&RuleChange::pay_instead(
            Players::You,
            Filter::Any,
            mana("{W}{U}{B}{R}{G}"),
        )),
    ])
    .card();
