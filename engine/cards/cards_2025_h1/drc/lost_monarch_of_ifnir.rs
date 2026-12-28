// Generated from the card store by `just card header`: notes go below the end marker.
//! Lost Monarch of Ifnir {3}{B}
//! Creature — Zombie Noble, 4/4
//!
//! Afflict 3 (Whenever this creature becomes blocked, defending player loses 3 life.)
//! Other Zombies you control have afflict 3.
//! At the beginning of your second main phase, if a player was dealt combat damage by a Zombie this
//! turn, mill three cards, then you may return a creature card from your graveyard to your hand.
// End of the generated card header.
// Provisional (proof, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::LostMonarchOfIfnir
    .abilities(&[
        Ability::afflict(3),
        Ability::static_ability(&LayerSpec {
            affected: Objects::Other(&permanents(Filter::All(&[
                Filter::Whose(&Players::You),
                Filter::Subtype(Subtype::Zombie),
            ]))),
            condition: None,
            modifications: &[Modification::grant(0)],
        }),
        Ability::triggered(&Trigger::first_step(TurnStep::PostcombatMain, Players::You))
            .only_if(&Condition::DealtCombatDamageBy {
                players: Players::EachPlayer,
                sources: &Filter::Subtype(Subtype::Zombie),
            })
            .effect(&sequence(&[
                mill(you(), 3),
                sequence(&[
                    may_choose(
                        you(),
                        cards_in(Zone::Graveyard, &you(), Filter::Types(Types::CREATURE)),
                        Prompt::new(Purpose::Choose)
                            .most(1)
                            .places(Place::Hand, Place::None),
                    ),
                    return_to_hand(those()),
                ]),
            ])),
    ])
    .wordings(&[Wording::of(2).joined(&[Join::Then])])
    .grants(&[Ability::afflict(3)])
    .card();
