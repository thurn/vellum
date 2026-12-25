// Generated from the card store by `just card header`: notes go below the end marker.
//! Vraska, Betrayal's Sting {4}{B}{B/P}
//! Legendary Planeswalker — Vraska, loyalty 6
//!
//! Compleated ({B/P} can be paid with {B} or 2 life. If life was paid, this planeswalker enters
//! with two fewer loyalty counters.)
//! 0: You draw a card and lose 1 life. Proliferate.
//! −2: Target creature becomes a Treasure artifact with "{T}, Sacrifice this artifact: Add one mana
//! of any color" and loses all other card types and abilities.
//! −9: If target player has fewer than nine poison counters, they get a number of poison counters
//! equal to the difference.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// The target player's poison counters.
const POISON: Amount = Amount::PlayerCounters(target_player(), CounterKind::Poison);

pub static CARD: CardDef = Printed::VraskaBetrayalsSting
    .abilities(&[
        Ability::compleated(),
        Ability::activated(Cost::loyalty(0))
            .joined(&[vellum_card::Join::And, vellum_card::Join::Stop])
            .effect(&sequence(&[
                draw(you(), 1),
                lose_life(you(), 1),
                Effect::Proliferate,
            ])),
        Ability::activated(Cost::loyalty(-2))
            .target(&TargetSpec::creature())
            .effect(&modify(
                target(),
                &[
                    Modification::SetTypes(Types::ARTIFACT),
                    Modification::SetSubtype(Subtype::Treasure),
                    Modification::LoseAllAbilities,
                    Modification::grant(0),
                ],
                Duration::Indefinite,
            )),
        Ability::activated(Cost::loyalty(-9))
            .target(&TargetSpec::player())
            .effect(&if_then(
                Condition::Compare(POISON, Comparison::LessThan, Amount::Fixed(9)),
                &Effect::AddPlayerCounters {
                    player: target_player(),
                    kind: CounterKind::Poison,
                    count: Amount::Difference(&Amount::Fixed(9), &POISON),
                },
            )),
    ])
    .grants(&[Ability::mana(
        Cost::of_parts(&[CostPart::TAP, CostPart::SACRIFICE]),
        ManaSet::any_color(1),
    )])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
