// Generated from the card store by `just card header`: notes go below the end marker.
//! Unstable Glyphbridge {3}{W}{W}
//! Artifact
//!
//! When this artifact enters, if you cast it, for each player, choose a creature with power 2 or
//! less that player controls. Then destroy all creatures except creatures chosen this way.
//! Craft with artifact {3}{W}{W} ({3}{W}{W}, Exile this artifact, Exile another artifact you
//! control or an artifact card from your graveyard: Return this card transformed under its owner's
//! control. Craft only as a sorcery.)
//!
//! Sandswirl Wanderglyph
//! Artifact Creature — Golem, 5/3
//!
//! Flying
//! Whenever an opponent casts a spell during their turn, they can't attack you or planeswalkers you
//! control this turn.
//! Each opponent who attacked you or a planeswalker you control this turn can't cast spells.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "They can't attack you or planeswalkers you control."
static PROTECTED: RuleChange = RuleChange {
    players: Players::You,
    what: Governed::BeAttackedWithPlaneswalkers,
    when: When::Never,
};

pub static CARD: CardDef = card_with_shape(
    Card::UnstableGlyphbridge,
    PrintedShape::UnstableGlyphbridge,
    &[
        Printed::UnstableGlyphbridge.abilities(&[
            when_enters(&sequence(&[
                for_each_player(
                    each_player(),
                    &choose(
                        you(),
                        permanents_controlled_by(
                            &Players::ThatPlayer,
                            Filter::All(&[creature(), power_at_most(2)]),
                        ),
                        Prompt::new(Purpose::Choose).most(1),
                    ),
                ),
                destroy(Objects::ExceptThose(&permanents(creature()))),
            ]))
            .only_if(&Condition::Cast(Objects::This)),
            Ability::craft(Cost::of(
                mana("{3}{W}{W}"),
                &CostPart::craft(Chosen::materials(
                    Filter::Types(Types::ARTIFACT),
                    Measure::Count(1),
                )),
            )),
        ]),
        Printed::SandswirlWanderglyph
            .keywords(Keywords::FLYING)
            .abilities(&[
                Trigger::casts(Players::EachOpponent, Filter::Any)
                    .while_(&Condition::TurnOf(Players::ThatPlayer))
                    .effect(&change_rule(&PROTECTED, Duration::EndOfTurn)),
                Ability::rule_change(&RuleChange {
                    players: Players::OpponentsWhoAttackedYou,
                    what: Governed::CastSpells(Filter::Any),
                    when: When::Never,
                }),
            ]),
    ],
);
