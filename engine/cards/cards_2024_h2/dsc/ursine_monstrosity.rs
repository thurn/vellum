// Generated from the card store by `just card header`: notes go below the end marker.
//! Ursine Monstrosity {2}{G}
//! Creature — Bear Mutant, 3/3
//!
//! Trample
//! At the beginning of combat on your turn, mill a card and choose an opponent at random. This
//! creature attacks that player this combat if able. Until end of turn, this creature gains
//! indestructible and gets +1/+1 for each card type among cards in your graveyard.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "This creature attacks that player this combat if able.", of the opponent just chosen.
static ATTACKS_THAT_PLAYER: RuleChange = RuleChange {
    players: Players::Chosen,
    what: Governed::AttacksPlayerIfAble(Objects::This),
    when: When::AsUsual,
};

/// "For each card type among cards in your graveyard".
const TYPES: Amount = Amount::CardTypesAmong(&graveyard_of(&Players::You));

pub static CARD: CardDef = Printed::UrsineMonstrosity
    .keywords(Keywords::TRAMPLE)
    .abilities(&[
        Ability::triggered(&Trigger::step(TurnStep::BeginningOfCombat, Players::You)).effect(
            &sequence(&[
                mill(you(), 1),
                Effect::Choice(ChoiceEffect::OpponentAtRandom {
                    not_attacked_last_combat: false,
                }),
                change_rule(&ATTACKS_THAT_PLAYER, Duration::EndOfCombat),
                modify(
                    this(),
                    &[
                        Modification::AddKeywords(Keywords::INDESTRUCTIBLE),
                        Modification::plus_pt_by(&TYPES, &TYPES),
                    ],
                    Duration::EndOfTurn,
                ),
            ]),
        ),
    ])
    .card();
