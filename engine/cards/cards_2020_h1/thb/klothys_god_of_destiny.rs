// Generated from the card store by `just card header`: notes go below the end marker.
//! Klothys, God of Destiny {1}{R}{G}
//! Legendary Enchantment Creature — God, 4/5
//!
//! Indestructible
//! As long as your devotion to red and green is less than seven, Klothys isn't a creature.
//! At the beginning of your first main phase, exile target card from a graveyard. If it was a land
//! card, add {R} or {G}. Otherwise, you gain 2 life and Klothys deals 2 damage to each opponent.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
pub static CARD: CardDef = Printed::KlothysGodOfDestiny
    .keywords(Keywords::INDESTRUCTIBLE)
    .abilities(&[
        Ability::static_ability(&LayerSpec {
            affected: Objects::This,
            condition: Some(Condition::Compare(
                Amount::Devotion {
                    players: Players::You,
                    colors: Colors::RED.union(Colors::GREEN),
                },
                Comparison::LessThan,
                Amount::Fixed(7),
            )),
            modifications: &[Modification::RemoveTypes(Types::CREATURE)],
        }),
        Ability::triggered(&Trigger::first_step(TurnStep::PrecombatMain, Players::You))
            .target(&TargetSpec::one(TargetKind::GraveyardCard, Filter::Any))
            .effect(&sequence(&[
                exile(target()),
                if_else(
                    Condition::Is(Objects::ExiledThisWay, Filter::Types(Types::LAND)),
                    &one_of(&[
                        add_mana_of_kind(you(), ManaColor::Red, Amount::Fixed(1)),
                        add_mana_of_kind(you(), ManaColor::Green, Amount::Fixed(1)),
                    ]),
                    &sequence(&[
                        gain_life(you(), 2),
                        Effect::DealDamage {
                            to: Recipients::Players(Players::EachOpponent),
                            amount: Amount::Fixed(2),
                        },
                    ]),
                ),
            ])),
    ])
    .card();
