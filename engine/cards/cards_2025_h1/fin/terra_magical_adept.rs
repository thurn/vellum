// Generated from the card store by `just card header`: notes go below the end marker.
//! Terra, Magical Adept {1}{R}{G}
//! Legendary Creature — Human Wizard Warrior, 4/2
//!
//! When Terra enters, mill five cards. Put up to one enchantment card milled this way into your
//! hand.
//! Trance — {4}{R}{G}, {T}: Exile Terra, then return it to the battlefield transformed under its
//! owner's control. Activate only as a sorcery.
//!
//! Esper Terra
//! Legendary Enchantment Creature — Saga Wizard, 6/6
//!
//! (As this Saga enters and after your draw step, add a lore counter.)
//! I, II, III — Create a token that's a copy of target nonlegendary enchantment you control. It
//! gains haste. If it's a Saga, put up to three lore counters on it. Sacrifice it at the beginning
//! of your next end step.
//! IV — Add {W}{W}, {U}{U}, {B}{B}, {R}{R}, and {G}{G}. Exile Esper Terra, then return it to the
//! battlefield (front face up).
//! Flying
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

/// "Target nonlegendary enchantment you control."
const ENCHANTMENT: TargetSpec = TargetSpec::permanent(Filter::All(&[
    Filter::Types(Types::ENCHANTMENT),
    Filter::Not(&Filter::Supertypes(Supertypes::LEGENDARY)),
    yours(),
]));

/// "Sacrifice it at the beginning of your next end step." It is said in both cases of "if it's a
/// Saga", because after a condition that fails "it" names nothing.
const SACRIFICE_IT: Effect = delay_with(2, those());

pub static CARD: CardDef = card_with_shape(
    Card::TerraMagicalAdept,
    PrintedShape::TerraMagicalAdept,
    &[
        Printed::TerraMagicalAdept
            .abilities(&[
                when_enters(&sequence(&[
                    mill(you(), 5),
                    may_choose(
                        you(),
                        Objects::Matching(&those(), Filter::Types(Types::ENCHANTMENT)),
                        Prompt::new(Purpose::Look)
                            .most(1)
                            .places(Place::Hand, Place::None),
                    ),
                    return_to_hand(those()),
                ])),
                Ability::activated(Cost::of(mana("{4}{R}{G}"), &[CostPart::TAP]))
                    .as_a_sorcery()
                    .effect(&sequence(&[exile(this()), return_transformed(those())])),
            ])
            .flavor_words(&[FlavorWord::new(1, "Trance")]),
        Printed::EsperTerra.keywords(Keywords::FLYING).abilities(&[
            Ability::chapters::<1, 3>()
                .target(&ENCHANTMENT)
                .effect(&sequence(&[
                    create_copy(you(), target()),
                    modify(
                        those(),
                        &[Modification::AddKeywords(Keywords::HASTE)],
                        Duration::Indefinite,
                    ),
                    if_else(
                        Condition::Is(those(), Filter::Subtype(Subtype::Saga)),
                        &sequence(&[
                            add_counters_up_to(those(), CounterKind::Lore, 3),
                            SACRIFICE_IT,
                        ]),
                        &SACRIFICE_IT,
                    ),
                ])),
            Ability::chapter(4).effect(&sequence(&[
                add_mana_of_kind(you(), ManaColor::White, Amount::Fixed(2)),
                add_mana_of_kind(you(), ManaColor::Blue, Amount::Fixed(2)),
                add_mana_of_kind(you(), ManaColor::Black, Amount::Fixed(2)),
                add_mana_of_kind(you(), ManaColor::Red, Amount::Fixed(2)),
                add_mana_of_kind(you(), ManaColor::Green, Amount::Fixed(2)),
                exile(this()),
                put_onto_battlefield(&onto_battlefield_under(those(), you())),
            ])),
            Ability::triggered(&Trigger::step(TurnStep::End, Players::You).next())
                .effect(&sacrifice(carried_objects_you_control())),
        ]),
    ],
);
