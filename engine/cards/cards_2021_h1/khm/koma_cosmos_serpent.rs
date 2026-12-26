// Generated from the card store by `just card header`: notes go below the end marker.
//! Koma, Cosmos Serpent {3}{G}{G}{U}{U}
//! Legendary Creature — Serpent, 6/6
//!
//! This spell can't be countered.
//! At the beginning of each upkeep, create a 3/3 blue Serpent creature token named Koma's Coil.
//! Sacrifice another Serpent: Choose one —
//! • Tap target permanent. Its activated abilities can't be activated this turn.
//! • Koma gains indestructible until end of turn.
// End of the generated card header.
// Provisional (rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

static KOMA_S_COIL: CardDef = Token::KomasCoil.card();

pub static CARD: CardDef = Printed::KomaCosmosSerpent
    .abilities(&[
        Ability::rule_change(&RuleChange {
            players: Players::EachPlayer,
            what: Governed::Counter(Objects::This),
            when: When::Never,
        }),
        Ability::triggered(&Trigger::step(TurnStep::Upkeep, Players::EachPlayer))
            .effect(&create_tokens(you(), &KOMA_S_COIL, 1)),
        Ability::activated_modal(
            Cost::of_parts(&[CostPart::sacrifice_another(Filter::Subtype(
                Subtype::Serpent,
            ))]),
            &Modal::choose_one(&[
                Mode::new(
                    &sequence(&[
                        Effect::Tap(target()),
                        change_rule(
                            &RuleChange {
                                players: Players::EachPlayer,
                                what: Governed::ActivateAbilitiesOf(target()),
                                when: When::Never,
                            },
                            Duration::EndOfTurn,
                        ),
                    ]),
                    &[TargetSpec::permanent(Filter::Any)],
                ),
                Mode::new(
                    &modify(
                        this(),
                        &[Modification::AddKeywords(Keywords::INDESTRUCTIBLE)],
                        Duration::EndOfTurn,
                    ),
                    &[],
                ),
            ]),
        ),
    ])
    .card()
    .creating(&[&KOMA_S_COIL]);
