// Generated from the card store by `just card header`: notes go below the end marker.
//! World War Hulk {3}{G}{G}
//! Enchantment — Saga
//!
//! (As this Saga enters and after your draw step, add a lore counter. Sacrifice after III.)
//! I — The next red or green creature spell you cast this turn can be cast without paying its mana
//! cost.
//! II — Put three +1/+1 counters on target creature you control.
//! III — Choose target creature you control. Until end of turn, double its power and toughness and
//! it gains trample.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "Red or green creature spells you cast can be cast without paying their mana costs", which
/// chapter I says of the next one.
const RED_OR_GREEN_FREE: RuleChange = RuleChange::cast_without_paying(
    Players::You,
    Filter::All(&[
        Filter::Types(Types::CREATURE),
        Filter::Colors(Colors::RED.union(Colors::GREEN)),
    ]),
    None,
);

pub static CARD: CardDef = Printed::WorldWarHulk
    .abilities(&[
        Ability::chapter(1).effect(&Effect::Keyword(&KeywordEffect::NextSpell(
            NextSpellEffect::NextSpellFree(you(), &RED_OR_GREEN_FREE),
        ))),
        Ability::chapter(2)
            .target(&TargetSpec::permanent(creature_you_control()))
            .effect(&add_counters(target(), CounterKind::PlusOne, 3)),
        Ability::chapter(3)
            .target(&TargetSpec::permanent(creature_you_control()))
            .effect(&modify(
                target(),
                &[
                    Modification::MultiplyPt {
                        factor: 2,
                        power: true,
                        toughness: true,
                    },
                    Modification::AddKeywords(Keywords::TRAMPLE),
                ],
                Duration::EndOfTurn,
            )),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const HULK: &str = Card::WorldWarHulk;
    const FOREST: &str = Card::Forest;

    const FREE_BEARS: Action = Action::Cast {
        player: P0,
        card: Prop::GreenCreature,
        face: FaceIx::FRONT,
        costs: Castings::FREE,
    };

    const fn may_cast_bears(available: bool) -> Action {
        Action::assert(Assertion::CastAvailable {
            player: P0,
            zone: Zone::Hand,
            card: Prop::GreenCreature,
            available,
        })
    }

    pub const SCENARIOS: &[Scenario] = &[
        // The colorless creature spell is of another kind, so it leaves the offer.
        Scenario::new("World War Hulk lets only the next red or green creature be cast free")
            .hand(
                P0,
                &[
                    HULK,
                    Prop::ColorlessCreature,
                    Prop::GreenCreature,
                    Prop::GreenCreature,
                ],
            )
            .battlefield(P0, &[FOREST; 5])
            .actions(&[
                ME.casts(HULK),
                Resolve,
                may_cast_bears(false),
                Resolve,
                ME.casts(Prop::ColorlessCreature),
                Resolve,
                may_cast_bears(true),
                FREE_BEARS,
                Resolve,
                ME.controls(Prop::GreenCreature, 1),
                may_cast_bears(false),
            ]),
        Scenario::new("World War Hulk's offer ends with the turn")
            .hand(P0, &[HULK, Prop::GreenCreature])
            .battlefield(P0, &[FOREST; 5])
            .actions(&[
                ME.casts(HULK),
                Resolve,
                Resolve,
                may_cast_bears(true),
                advance_to(3, TurnStep::PrecombatMain),
                // Pass, play the land drawn, and cast the creature for its mana cost.
                ME.deciding(DecisionKind::Priority, 3),
            ]),
    ];
}
