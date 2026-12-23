// Generated from the card store by `just card header`: notes go below the end marker.
//! Norman Osborn {1}{U}
//! Legendary Creature — Human Scientist Villain, 1/1
//!
//! Norman Osborn can't be blocked.
//! Whenever Norman Osborn deals combat damage to a player, he connives. (Draw a card, then discard
//! a card. If you discarded a nonland card, put a +1/+1 counter on this creature.)
//! {1}{U}{B}{R}: Transform Norman Osborn. Activate only as a sorcery.
//!
//! Green Goblin {1}{U}{B}{R}
//! Legendary Creature — Goblin Human Villain, 3/3
//!
//! Flying, menace
//! Spells you cast from your graveyard cost {2} less to cast.
//! Goblin Formula — Each nonland card in your graveyard has mayhem. The mayhem cost is equal to its
//! mana cost. (You may cast a card from your graveyard for its mayhem cost if you discarded it this
//! turn. Timing rules still apply.)
// End of the generated card header.
// Provisional (sampled): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "Each nonland card in your graveyard has mayhem. The mayhem cost is equal to its mana cost."
static GRANT_MAYHEM: LayerSpec = LayerSpec {
    affected: Objects::Everywhere(Filter::All(&[
        nonland(),
        yours(),
        Filter::InZone(Zone::Graveyard),
    ])),
    condition: None,
    modifications: &[Modification::GrantMayhem],
};

pub static CARD: CardDef = card_with_shape(
    Card::NormanOsborn,
    PrintedShape::NormanOsborn,
    &[
        Printed::NormanOsborn.abilities(&[
            Ability::rule_change(&RuleChange {
                players: Players::You,
                what: Governed::BeBlocked(Objects::This),
                when: When::AsUsual,
            }),
            Ability::triggered(&Trigger::DEALS_COMBAT_DAMAGE_TO_A_PLAYER).effect(&connives(this())),
            Ability::activated(Cost::mana(mana("{1}{U}{B}{R}")))
                .effect(&transform(this()))
                .as_a_sorcery(),
        ]),
        Printed::GreenGoblin
            .keywords(Keywords::FLYING.union(Keywords::MENACE))
            .abilities(&[
                Ability::rule_change(&RuleChange::spell_costs(
                    Players::You,
                    Filter::InZone(Zone::Graveyard),
                    SpellCost::Less(2),
                )),
                Ability::static_ability(&GRANT_MAYHEM),
            ])
            .flavor_words(&[FlavorWord::new(1, "Goblin Formula")]),
    ],
);
