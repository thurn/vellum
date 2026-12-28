// Generated from the card store by `just card header`: notes go below the end marker.
//! Mistform Warchief {2}{U}
//! Creature — Illusion, 1/3
//!
//! Creature spells you cast that share a creature type with this creature cost {1} less to cast.
//! {T}: This creature becomes the creature type of your choice until end of turn.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const SHARED_TYPE_CREATURES_COST_LESS: RuleChange = RuleChange {
    players: Players::You,
    what: Governed::SpellCosts {
        spells: Filter::All(&[
            Filter::Types(Types::CREATURE),
            Filter::SharesCreatureTypeWithThis,
        ]),
        change: SpellCost::Less(1),
        nth: None,
    },
    when: When::AsUsual,
};

pub static CARD: CardDef = Printed::MistformWarchief
    .abilities(&[
        Ability::rule_change(&SHARED_TYPE_CREATURES_COST_LESS),
        Ability::activated(Cost::TAP).effect(&sequence(&[modify(
            this(),
            &[Modification::Chosen {
                kind: ChosenKind::CreatureType,
                set: true,
            }],
            Duration::EndOfTurn,
        )])),
    ])
    .wordings(&[Wording::of(0).refers(&[(1, Reference::The(ReferenceNoun::Creature))])])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("Mistform Warchief makes Goblins cheaper once it is a Goblin")
                .interaction(&[Card::GoblinPiker])
                .battlefield(P0, &[Card::Mountain, Card::MistformWarchief])
                .hand(P0, &[Card::GoblinPiker, Card::Mountain])
                .actions(&[
                    Action::assert(Assertion::CastAvailable {
                        player: P0,
                        zone: Zone::Hand,
                        card: Card::GoblinPiker,
                        available: false,
                    }),
                    ME.activates(Card::MistformWarchief, 1),
                    Resolve,
                    ME.chooses_named("Goblin"),
                    ME.casts(Card::GoblinPiker),
                    Resolve,
                    ME.controls(Card::GoblinPiker, 1),
                ]),
        ];
}
