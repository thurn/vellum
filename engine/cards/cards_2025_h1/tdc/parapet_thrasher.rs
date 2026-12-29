// Generated from the card store by `just card header`: notes go below the end marker.
//! Parapet Thrasher {2}{R}{R}
//! Creature — Dragon, 4/3
//!
//! Flying
//! Whenever one or more Dragons you control deal combat damage to an opponent, choose one that
//! hasn't been chosen this turn —
//! • Destroy target artifact that opponent controls.
//! • This creature deals 4 damage to each other opponent.
//! • Exile the top card of your library. You may play it this turn.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

const YOUR_DRAGONS: Filter = Filter::All(&[Filter::Subtype(Subtype::Dragon), yours()]);

const EACH_OTHER_OPPONENT: Players = Players::Who(
    &Players::EachOpponent,
    &Condition::Not(&Condition::IsPlayer(Players::You, Players::ThatPlayer)),
);

static MODES: Modal = Modal::choose(
    ModeCount::ONE_UNCHOSEN_THIS_TURN,
    &[
        Mode::new(
            &destroy(target()),
            &[
                TargetSpec::one(TargetKind::Permanent, Filter::Types(Types::ARTIFACT))
                    .that_player_controls(),
            ],
        ),
        Mode::new(
            &Effect::DealDamage {
                to: Recipients::Players(EACH_OTHER_OPPONENT),
                amount: Amount::Fixed(4),
            },
            &[],
        ),
        Mode::new(
            &sequence(&[
                exile(top_of_library(&you(), 1)),
                permit_cast(
                    you(),
                    those(),
                    Duration::EndOfTurn,
                    CastTerms::PLAIN.played(),
                ),
            ]),
            &[],
        ),
    ],
);

pub static CARD: CardDef = Printed::ParapetThrasher
    .keywords(Keywords::FLYING)
    .abilities(&[Ability::triggered(&Trigger::combat_damage_batch(
        YOUR_DRAGONS,
        Players::EachOpponent,
    ))
    .choosing(&MODES)])
    .card();
