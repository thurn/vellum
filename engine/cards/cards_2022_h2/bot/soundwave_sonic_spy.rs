// Generated from the card store by `just card header`: notes go below the end marker.
//! Soundwave, Sonic Spy {1}{W}{U}{B}
//! Legendary Artifact Creature — Robot, 5/4
//!
//! More Than Meets the Eye {2}{W}{U}{B} (You may cast this card converted for {2}{W}{U}{B}.)
//! Whenever one or more creature tokens you control deal combat damage to a player, exile target
//! instant or sorcery card with mana value equal to the damage dealt from their graveyard. Copy it.
//! You may cast the copy without paying its mana cost. If you do, convert Soundwave.
//!
//! Soundwave, Superior Captain
//! Legendary Artifact
//!
//! Whenever you cast a spell with an odd mana value, convert Soundwave. If you do, create Ravage, a
//! legendary 3/3 black Robot artifact creature token with menace and deathtouch.
//! Whenever you cast a spell with an even mana value, convert Soundwave. If you do, create
//! Laserbeak, a legendary 2/2 blue Robot artifact creature token with flying and hexproof.
// End of the generated card header.
// Provisional (proof, oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::KeywordEffect;

const MORE_THAN_MEETS_THE_EYE: &[CastingOption] =
    &[CastingOption::MoreThanMeetsTheEye(mana("{2}{W}{U}{B}"))];
const CONVERT: Effect = Effect::Keyword(&KeywordEffect::Convert(this()));

static RAVAGE: CardDef = Token::Ravage
    .keywords(Keywords::MENACE.union(Keywords::DEATHTOUCH))
    .card();
static LASERBEAK: CardDef = Token::Laserbeak
    .keywords(Keywords::FLYING.union(Keywords::HEXPROOF))
    .card();

/// "Whenever one or more creature tokens you control deal combat damage to a player."
const TOKENS_DEAL_DAMAGE: Trigger = Trigger::combat_damage_batch(
    Filter::All(&[
        Filter::Types(Types::CREATURE),
        Filter::Token,
        Filter::Whose(&Players::You),
    ]),
    Players::EachPlayer,
);

pub static CARD: CardDef = card_with_shape(
    Card::SoundwaveSonicSpy,
    PrintedShape::SoundwaveSonicSpy,
    &[
        Printed::SoundwaveSonicSpy
            .casting(MORE_THAN_MEETS_THE_EYE)
            .abilities(&[Ability::triggered(&TOKENS_DEAL_DAMAGE)
                .target(
                    &TargetSpec::graveyard_card(Filter::All(&[
                        instant_or_sorcery(),
                        Filter::stat(
                            Stat::ManaValue,
                            Comparison::Equal,
                            StatValue::Amount(&Amount::Carried),
                        ),
                    ]))
                    .that_player_controls(),
                )
                .effect(&sequence(&[
                    exile(target()),
                    may_cast_copy_free(Players::You, those()),
                    if_then(if_you_do(), &CONVERT),
                ]))]),
        Printed::SoundwaveSuperiorCaptain
            .casting(MORE_THAN_MEETS_THE_EYE)
            .abilities(&[
                Ability::triggered(&Trigger::casts(Players::You, mana_value_odd())).effect(
                    &sequence(&[
                        CONVERT,
                        if_then(if_you_do(), &create_tokens(you(), &RAVAGE, 1)),
                    ]),
                ),
                Ability::triggered(&Trigger::casts(Players::You, mana_value_even())).effect(
                    &sequence(&[
                        CONVERT,
                        if_then(if_you_do(), &create_tokens(you(), &LASERBEAK, 1)),
                    ]),
                ),
            ]),
    ],
)
.creating(&[&RAVAGE, &LASERBEAK]);
