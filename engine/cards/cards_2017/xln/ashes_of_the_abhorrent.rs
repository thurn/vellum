// Generated from the card store by `just card header`: notes go below the end marker.
//! Ashes of the Abhorrent {1}{W}
//! Enchantment
//!
//! Players can't cast spells from graveyards or activate abilities of cards in graveyards.
//! Whenever a creature dies, you gain 1 life.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::AshesOfTheAbhorrent
    .abilities(&[
        Ability::rule_change(&RuleChange {
            players: Players::EachPlayer,
            what: Governed::CastFromZone {
                zones: ZoneSet::GRAVEYARD,
                spells: Filter::Any,
            },
            when: When::Never,
        }),
        Ability::rule_change(&RuleChange {
            players: Players::EachPlayer,
            what: Governed::ActivateAbilities {
                sources: AbilitySources::InZone(Zone::Graveyard),
                mana_abilities: true,
            },
            when: When::Never,
        }),
        Ability::triggered(
            &const {
                Trigger::of(
                    vellum_card::TriggerEvent::Dies,
                    vellum_card::Subject::A(Filter::Types(Types::CREATURE)),
                )
            },
        )
        .effect(&gain_life(you(), 1)),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const ASHES: &str = Card::AshesOfTheAbhorrent;
    const SKELETON: &str = Card::ReassemblingSkeleton;
    const WRAPPINGS: &str = Card::CurseclothWrappings;
    const BEARS: &str = Card::GrizzlyBears;
    const SORCERER: &str = Card::ProdigalSorcerer;

    const fn activatable(card: &'static str, available: bool) -> Action {
        Action::assert(Assertion::ActivationAvailable {
            player: P0,
            card,
            available,
        })
    }

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("Ashes stops a graveyard activation and not one on the battlefield")
            .interaction(&[SKELETON, SORCERER])
            .battlefield(P0, &[ASHES, SORCERER, Card::Swamp, Card::Swamp])
            .graveyard(P0, &[SKELETON])
            .actions(&[activatable(SKELETON, false), activatable(SORCERER, true)]),
        Scenario::new("Ashes stops an ability that an effect gave a card in a graveyard")
            .interaction(&[WRAPPINGS])
            .battlefield(
                P0,
                &[ASHES, WRAPPINGS, Card::Forest, Card::Forest, Card::Island],
            )
            .hand(P0, &[Card::Plains])
            .graveyard(P0, &[BEARS])
            .actions(&[
                ME.activates(WRAPPINGS, 1),
                Resolve,
                activatable(BEARS, false),
            ]),
    ];
}
