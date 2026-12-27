// Generated from the card store by `just card header`: notes go below the end marker.
//! Chandra, Fire of Kaladesh {1}{R}{R}
//! Legendary Creature — Human Shaman, 2/2
//!
//! Whenever you cast a red spell, untap Chandra.
//! {T}: Chandra deals 1 damage to target player or planeswalker. If Chandra has dealt 3 or more
//! damage this turn, exile her, then return her to the battlefield transformed under her owner's
//! control.
//!
//! Chandra, Roaring Flame
//! Legendary Planeswalker — Chandra, loyalty 4
//!
//! +1: Chandra deals 2 damage to target player or planeswalker.
//! −2: Chandra deals 2 damage to target creature.
//! −7: Chandra deals 6 damage to each opponent. Each player dealt damage this way gets an emblem
//! with "At the beginning of your upkeep, this emblem deals 3 damage to you."
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "Target player or planeswalker."
const PLAYER_OR_PLANESWALKER: TargetSpec = TargetSpec::one(
    TargetKind::PermanentOrPlayer,
    Filter::Types(Types::PLANESWALKER),
);

/// If Chandra leaves in response to her ability, she still deals the damage, but [CR 400.7] makes
/// her “a new object with no memory of, or relation to, its previous existence,” so the ability
/// cannot exile and return her.
///
/// [CR 400.7]: https://yawgatog.com/resources/magic-rules/#R4007
pub static CARD: CardDef = card_with_shape(
    Card::ChandraFireOfKaladesh,
    PrintedShape::ChandraFireOfKaladesh,
    &[
        Printed::ChandraFireOfKaladesh.abilities(&[
            Ability::triggered(&Trigger::casts(Players::You, Filter::Colors(Colors::RED)))
                .effect(&Effect::Untap(this())),
            Ability::activated(Cost::TAP)
                .target(&PLAYER_OR_PLANESWALKER)
                .effect(&sequence(&[
                    deal_damage_to_any_target(1),
                    if_then(
                        Condition::Compare(
                            Amount::DamageBySourceThisTurn(Objects::This),
                            Comparison::AtLeast,
                            Amount::Fixed(3),
                        ),
                        &sequence(&[exile(this()), return_transformed(those())]),
                    ),
                ])),
        ]),
        Printed::ChandraRoaringFlame.abilities(&[
            Ability::loyalty(1)
                .target(&PLAYER_OR_PLANESWALKER)
                .effect(&deal_damage_to_any_target(2)),
            Ability::loyalty(-2)
                .target(&TargetSpec::creature())
                .effect(&Effect::DealDamage {
                    to: Recipients::Permanents(target()),
                    amount: Amount::Fixed(2),
                }),
            Ability::loyalty(-7).effect(&sequence(&[
                deal_damage_to(each_opponent(), 6),
                get_emblem(Players::DamagedThisWay, &EMBLEM),
            ])),
        ]),
    ],
)
.creating(&[&EMBLEM]);

pub static EMBLEM: CardDef = card(
    "Chandra, Roaring Flame Emblem",
    &[Face::EMPTY.abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::You))
            .effect(&deal_damage_to(you(), 3)),
    ])],
);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    /// The back face's name, which the transformed permanent has (CR 712.6d).
    const ROARING_FLAME: &str = "Chandra, Roaring Flame";

    pub const SCENARIOS: &[Scenario] =
        &[
            Scenario::new("−7's emblem deals the opponent 3 damage in each of their upkeeps")
                .permanents(
                    P0,
                    &[Permanent::new(Card::ChandraFireOfKaladesh)
                        .transformed()
                        .counters(CounterKind::Loyalty, 7)],
                )
                // A land to play, so that the game waits in this turn after the ability resolves.
                .hand(P0, &[Card::Mountain])
                .library(P0, &[Card::Mountain, Card::Mountain])
                .library(P1, &[Card::Plains, Card::Plains])
                .actions(&[
                    ME.activates(ROARING_FLAME, 2), // −7
                    THEM.life(14),
                    ME.has(Zone::Graveyard, Card::ChandraFireOfKaladesh, 1),
                    advance_to(2, TurnStep::PrecombatMain),
                    THEM.life(11),
                    // It is the opponent's emblem, so nothing happens in Chandra's controller's upkeep.
                    advance_to(3, TurnStep::PrecombatMain),
                    THEM.life(11),
                    ME.life(20),
                ]),
        ];
}
