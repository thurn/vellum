// Generated from the card store by `just card header`: notes go below the end marker.
//! Mohiam, Imperial Truthsayer {1}{U}{B}
//! Legendary Creature — Human Advisor, 1/3
//!
//! {T}: Look at the top card of target player's library. You may put it into their graveyard.
//! At the beginning of your end step, you may pay {2}. When you do, exile the top card of two
//! target players' libraries. For each nonland card exiled this way, its owner loses life equal to
//! its mana value and it becomes plotted. (Its owner may cast it as a sorcery on a later turn
//! without paying its mana cost.)
// End of the generated card header.
// Provisional (proof, no-oracle, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "For each nonland card exiled this way, its owner loses life equal to its mana value and it
/// becomes plotted."
static PUNISH_AND_PLOT: Effect = sequence(&[
    Effect::LoseLife {
        player: Players::OwnerOf(Objects::Each),
        amount: Amount::ManaValue(Objects::Each),
    },
    permit_cast(
        Players::OwnerOf(Objects::Each),
        Objects::Each,
        Duration::Indefinite,
        CastTerms::PLOTTED,
    ),
]);

pub static CARD: CardDef = Printed::MohiamImperialTruthsayer
    .abilities(&[
        Ability::activated(Cost::TAP)
            .target(&TargetSpec::player())
            .effect(&sequence(&[
                look_at(you(), top_of_library(&target_player(), 1)),
                may(
                    you(),
                    &put_into_graveyard(top_of_library(&target_player(), 1)),
                ),
            ])),
        Ability::triggered(&Trigger::step(TurnStep::End, Players::You)).effect(&sequence(&[
            may_pay(you(), mana("{2}")),
            reflexive(Condition::Did, 2),
        ])),
        Ability::triggered(&Trigger::REFLEXIVE)
            .target(&TargetSpec::exactly(2, TargetKind::Player, Filter::Any))
            .effect(&sequence(&[
                exile(top_of_library(&target_player(), 1)),
                for_each_object(
                    Objects::Matching(&Objects::Those, nonland()),
                    &PUNISH_AND_PLOT,
                ),
            ])),
    ])
    .wordings(&[Wording::of(0).refers(&[(0, Reference::It)])])
    .card();
