// Generated from the card store by `just card header`: notes go below the end marker.
//! Gutter Skulker {3}{U}
//! Creature — Spirit, 3/3
//!
//! This creature can't be blocked as long as it's attacking alone.
//! Disturb {3}{U} (You may cast this card from your graveyard transformed for its disturb cost.)
//!
//! Gutter Shortcut
//! Enchantment — Aura
//!
//! Enchant creature
//! Enchanted creature can't be blocked as long as it's attacking alone.
//! If Gutter Shortcut would be put into a graveyard from anywhere, exile it instead.
// End of the generated card header.
// Provisional (proof, oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static SKULKER_ALONE: RuleChange = RuleChange {
    players: Players::You,
    what: Governed::BeBlocked(this()),
    when: When::AsUsual,
};

static ENCHANTED_ALONE: RuleChange = RuleChange {
    players: Players::You,
    what: Governed::BeBlocked(Objects::AttachedTo),
    when: When::AsUsual,
};

pub static CARD: CardDef = card_with_shape(
    Card::GutterSkulker,
    PrintedShape::GutterSkulker,
    &[
        Printed::GutterSkulker
            .abilities(&[
                Ability::rule_change(&SKULKER_ALONE).only_if(&Condition::AttackingAlone(this()))
            ])
            .casting(&[CastingOption::Disturb(mana("{3}{U}"))]),
        Printed::GutterShortcut
            .abilities(&[
                Ability::spell().target(&TargetSpec::creature()),
                Ability::rule_change(&ENCHANTED_ALONE)
                    .only_if(&Condition::AttackingAlone(Objects::AttachedTo)),
                Ability::replacing(&Replacement::put_into(
                    &Filter::Named("Gutter Shortcut"),
                    Zone::Graveyard,
                    Zone::Exile,
                )),
            ])
            .casting(&[CastingOption::Disturb(mana("{3}{U}"))]),
    ],
);
