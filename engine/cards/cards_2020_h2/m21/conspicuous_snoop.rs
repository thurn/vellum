// Generated from the card store by `just card header`: notes go below the end marker.
//! Conspicuous Snoop {R}{R}
//! Creature — Goblin Rogue, 2/2
//!
//! Play with the top card of your library revealed.
//! You may cast Goblin spells from the top of your library.
//! As long as the top card of your library is a Goblin card, this creature has all activated
//! abilities of that card.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const GOBLIN: Filter = Filter::Subtype(Subtype::Goblin);

/// "All activated abilities of that card", the top card of your library if it is a Goblin card.
static TOP_GOBLIN: Lent = Lent {
    from: LentFrom::LibraryTop(GOBLIN),
    which: Lends::Activated,
};

pub static CARD: CardDef = Printed::ConspicuousSnoop
    .abilities(&[
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::Player(PlayerRules::TOP_CARD_REVEALED),
            when: When::AsUsual,
        }),
        Ability::rule_change(&RuleChange {
            players: Players::You,
            what: Governed::CastFromLibraryTop {
                spells: GOBLIN,
                pay_life: false,
            },
            when: When::AsUsual,
        }),
        Ability::static_ability(&LayerSpec {
            affected: this(),
            condition: None,
            modifications: &[Modification::Lend(&TOP_GOBLIN)],
        }),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const fn lackey_offered(available: bool) -> Action {
        Action::assert(Assertion::CastAvailable {
            player: P0,
            zone: Zone::Library,
            card: Card::GoblinLackey,
            available,
        })
    }

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("Conspicuous Snoop casts Goblin Lackey from the top of the library")
                .interaction(&[Card::GoblinLackey])
                .battlefield(P0, &[Card::ConspicuousSnoop, Card::Mountain])
                .library(P0, &[Card::GoblinLackey])
                .actions(&[
                    lackey_offered(true),
                    Action::cast(P0, Card::GoblinLackey),
                    Resolve,
                    Action::assert(Assertion::Controls {
                        player: P0,
                        card: Card::GoblinLackey,
                        count: 1,
                    }),
                ]),
        ];
}
