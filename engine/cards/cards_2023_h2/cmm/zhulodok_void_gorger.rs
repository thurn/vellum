// Generated from the card store by `just card header`: notes go below the end marker.
//! Zhulodok, Void Gorger {5}{C}
//! Legendary Creature — Eldrazi, 7/4
//!
//! Colorless spells you cast from your hand with mana value 7 or greater have "Cascade, cascade."
//! (When you cast one, exile cards from the top of your library until you exile a nonland card that
//! costs less. You may cast it without paying its mana cost. Put the exiled cards on the bottom in
//! a random order. Then do it again.)
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "Colorless spells you cast from your hand with mana value 7 or greater have" cascade.
const HAVE_CASCADE: RuleChange = RuleChange {
    players: Players::You,
    what: Governed::GrantCastAbility {
        spells: Filter::All(&[
            Filter::Colorless,
            Filter::InZone(Zone::Hand),
            Filter::Not(&mana_value_at_most(6)),
        ]),
        grant: GrantIx::new(0),
    },
    when: When::AsUsual,
};

/// The game numbers a rule change by its static, so two statics give two instances of cascade.
static CASCADE: RuleChange = HAVE_CASCADE;
static CASCADE_AGAIN: RuleChange = HAVE_CASCADE;

pub static CARD: CardDef = Printed::ZhulodokVoidGorger
    .abilities(&[
        Ability::rule_change(&CASCADE),
        Ability::rule_change(&CASCADE_AGAIN),
    ])
    .grants(&[Ability::cascade()])
    .card();
