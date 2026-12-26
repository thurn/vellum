// Generated from the card store by `just card header`: notes go below the end marker.
//! Rowan, Scholar of Sparks {2}{R}
//! Legendary Planeswalker — Rowan, loyalty 2
//!
//! Instant and sorcery spells you cast cost {1} less to cast.
//! +1: Rowan deals 1 damage to each opponent. If you've drawn three or more cards this turn, she
//! deals 3 damage to each opponent instead.
//! −4: You get an emblem with "Whenever you cast an instant or sorcery spell, you may pay {2}. If
//! you do, copy that spell. You may choose new targets for the copy."
//!
//! Will, Scholar of Frost {4}{U}
//! Legendary Planeswalker — Will, loyalty 4
//!
//! Instant and sorcery spells you cast cost {1} less to cast.
//! +1: Up to one target creature has base power and toughness 0/2 until your next turn.
//! −3: Draw two cards.
//! −7: Exile up to five target permanents. For each permanent exiled this way, its controller
//! creates a 4/4 blue and red Elemental creature token.
// End of the generated card header.
// Provisional (proof, oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
// Token printings as made by: Rowan, Scholar of Sparks // Will, Scholar of Frost
pub static EMBLEM: CardDef = card(
    "Rowan, Scholar of Sparks // Will, Scholar of Frost Emblem",
    &[Face::EMPTY.abilities(&[Ability::triggered(&Trigger::casts(
        Players::You,
        instant_or_sorcery(),
    ))
    .effect(&sequence(&[
        may_pay(you(), mana("{2}")),
        if_then(if_you_do(), &copy_spell(Objects::TriggeredOn)),
    ]))])],
);
static ELEMENTAL: CardDef = Token::ElementalToken.card();

pub static CARD: CardDef = card_with_shape(
    Card::RowanScholarOfSparks,
    PrintedShape::RowanScholarOfSparks,
    &[
        Printed::RowanScholarOfSparks
            .abilities(&[
                Ability::rule_change(&RuleChange::spell_costs(
                    Players::You,
                    Filter::Types(Types::INSTANT.union(Types::SORCERY)),
                    SpellCost::Less(1),
                )),
                Ability::activated(Cost::loyalty(1)).effect(&if_else(
                    Condition::Compare(
                        Amount::Tally(Players::You, Tally::CardsDrawn, Span::ThisTurn),
                        Comparison::AtLeast,
                        Amount::Fixed(3),
                    ),
                    &Effect::DealDamage {
                        to: Recipients::Players(each_opponent()),
                        amount: Amount::Fixed(3),
                    },
                    &Effect::DealDamage {
                        to: Recipients::Players(each_opponent()),
                        amount: Amount::Fixed(1),
                    },
                )),
                Ability::activated(Cost::loyalty(-4)).effect(&get_emblem(you(), &EMBLEM)),
            ])
            .wordings(&[
                Wording::of(1).refers(&[(1, Reference::It)]),
                Wording::of(2)
                    .joined(&[Join::Stop, Join::Stop])
                    .refers(&[(0, Reference::That(ReferenceNoun::Spell))]),
            ])
            .flavor_words(&[FlavorWord::instead_if(1, "")]),
        Printed::WillScholarOfFrost
            .abilities(&[
                Ability::rule_change(&RuleChange::spell_costs(
                    Players::You,
                    Filter::Types(Types::INSTANT.union(Types::SORCERY)),
                    SpellCost::Less(1),
                )),
                Ability::activated(Cost::loyalty(1))
                    .target(&TargetSpec::up_to_one(
                        TargetKind::Permanent,
                        Filter::Types(Types::CREATURE),
                    ))
                    .effect(&modify(
                        target(),
                        &[Modification::SetBasePt(
                            &Amount::Fixed(0),
                            &Amount::Fixed(2),
                        )],
                        Duration::UntilYourNextTurn,
                    )),
                Ability::activated(Cost::loyalty(-3)).effect(&draw(you(), 2)),
                Ability::activated(Cost::loyalty(-7))
                    .target(&TargetSpec::up_to(5, TargetKind::Permanent, Filter::Any))
                    .effect(&sequence(&[
                        exile(target()),
                        for_each_player(
                            each_player(),
                            &create_tokens_arriving(
                                that_player(),
                                &ELEMENTAL,
                                Amount::ThoseOf(that_player()),
                                Arrival::NONE,
                            ),
                        ),
                    ])),
            ])
            .wordings(&[Wording::of(3).refers(&[(0, Reference::It)])]),
    ],
)
.creating(&[&EMBLEM, &ELEMENTAL]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    pub const SCENARIOS: &[Scenario] = &[];
}
