// Generated from the card store by `just card header`: notes go below the end marker.
//! Nissa, Vastwood Seer {2}{G}
//! Legendary Creature — Elf Scout, 2/2
//!
//! When Nissa enters, you may search your library for a basic Forest card, reveal it, put it into
//! your hand, then shuffle.
//! Whenever a land you control enters, if you control seven or more lands, exile Nissa, then return
//! her to the battlefield transformed under her owner's control.
//!
//! Nissa, Sage Animist
//! Legendary Planeswalker — Nissa, loyalty 3
//!
//! +1: Reveal the top card of your library. If it's a land card, put it onto the battlefield.
//! Otherwise, put it into your hand.
//! −2: Create Ashaya, the Awoken World, a legendary 4/4 green Elemental creature token.
//! −7: Untap up to six target lands. They become 6/6 Elemental creatures. They're still lands.
// End of the generated card header.
// Provisional (proof, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;
use vellum_card::Subject;

const BASIC_FOREST: Filter = Filter::All(&[
    Filter::Supertypes(Supertypes::BASIC),
    Filter::Subtype(Subtype::Forest),
]);

const LAND_YOU_CONTROL: Filter = Filter::All(&[land(), yours()]);

const LAND_YOU_CONTROL_ENTERS: Trigger =
    Trigger::of(TriggerEvent::Enters, Subject::A(LAND_YOU_CONTROL));

const SEVEN_OR_MORE_LANDS: Condition = Condition::Compare(
    Amount::Count(&Objects::All {
        zone: Zone::Battlefield,
        filter: LAND_YOU_CONTROL,
    }),
    Comparison::AtLeast,
    Amount::Fixed(7),
);

static ASHAYA: CardDef = Token::AshayaTheAwokenWorld.card();

/// If Nissa leaves before her transform trigger resolves, [CR 400.7] makes her a new object so
/// the trigger cannot exile and return her. The `+1` ability reuses the revealed top card via
/// `Objects::Those`: a land enters the battlefield directly, a nonland goes to hand, and an
/// empty library does neither. The `−7` ability applies permanent `Duration::Indefinite` layer
/// modifications so animated lands remain 6/6 Elemental creatures with their land types and mana
/// abilities across turns.
///
/// [CR 400.7]: https://yawgatog.com/resources/magic-rules/#R4007
pub static CARD: CardDef = card_with_shape(
    Card::NissaVastwoodSeer,
    PrintedShape::NissaVastwoodSeer,
    &[
        Printed::NissaVastwoodSeer.abilities(&[
            when_enters(&may(
                you(),
                &search(you(), BASIC_FOREST, Found::RevealToHand),
            )),
            Ability::triggered(&LAND_YOU_CONTROL_ENTERS)
                .only_if(&SEVEN_OR_MORE_LANDS)
                .effect(&sequence(&[exile(this()), return_transformed(those())])),
        ]),
        Printed::NissaSageAnimist.abilities(&[
            Ability::loyalty(1).effect(&sequence(&[
                reveal(top_of_library(&Players::You, 1)),
                if_else(
                    Condition::Is(those(), land()),
                    &put_onto_battlefield(&onto_battlefield_under(those(), you())),
                    &return_to_hand(those()),
                ),
            ])),
            Ability::loyalty(-2).effect(&create_tokens(you(), &ASHAYA, 1)),
            Ability::loyalty(-7)
                .target(&TargetSpec::up_to(6, TargetKind::Permanent, land()))
                .effect(&sequence(&[
                    Effect::Untap(target()),
                    modify(
                        target(),
                        &[
                            Modification::SetBasePt(&Amount::Fixed(6), &Amount::Fixed(6)),
                            Modification::AddTypes(Types::CREATURE),
                            Modification::AddSubtype(Subtype::Elemental),
                        ],
                        Duration::Indefinite,
                    ),
                ])),
        ]),
    ],
)
.creating(&[&ASHAYA]);

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    const NISSA: &str = Card::NissaVastwoodSeer;
    /// The back face's name, which the transformed permanent has (CR 712.6d).
    const SAGE_ANIMIST: &str = "Nissa, Sage Animist";
    const ASHAYA_NAME: &str = "Ashaya, the Awoken World";

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("ETB may search for a basic Forest and put it into hand")
            .interaction(&[Card::BreedingPool])
            .hand(P0, &[NISSA])
            .battlefield(P0, &[Card::Forest; 3])
            .library(P0, &[Card::Forest, Card::BreedingPool])
            .library(P1, &[Card::Plains, Card::Plains])
            .actions(&[
                ME.casts(NISSA),
                Resolve,
                Resolve,
                ME.yes(),
                ME.picks_up_to(Card::Forest),
                ME.has(Zone::Hand, Card::Forest, 1),
                ME.controls(NISSA, 1),
            ]),
        Scenario::new("seventh land transforms Nissa into a planeswalker with loyalty 3")
            .battlefield(
                P0,
                &[
                    NISSA,
                    Card::Forest,
                    Card::Forest,
                    Card::Forest,
                    Card::Forest,
                    Card::Forest,
                    Card::Forest,
                ],
            )
            .hand(P0, &[Card::Forest])
            .library(P0, &[Card::Forest, Card::Forest])
            .library(P1, &[Card::Plains, Card::Plains])
            .actions(&[
                ME.plays(Card::Forest),
                Resolve,
                ME.creature(SAGE_ANIMIST, false),
                ME.has_loyalty(SAGE_ANIMIST, 3),
                ME.controls(Card::Forest, 7),
            ]),
        Scenario::new("sixth land does not transform Nissa")
            .battlefield(
                P0,
                &[
                    NISSA,
                    Card::Forest,
                    Card::Forest,
                    Card::Forest,
                    Card::Forest,
                    Card::Forest,
                ],
            )
            .hand(P0, &[Card::Forest])
            .library(P0, &[Card::Forest, Card::Forest])
            .library(P1, &[Card::Plains, Card::Plains])
            .actions(&[
                ME.plays(Card::Forest),
                ME.creature(NISSA, true),
                ME.controls(Card::Forest, 6),
            ]),
        Scenario::new("two lands entering only transform Nissa once")
            .interaction(&[Card::Explore])
            .battlefield(
                P0,
                &[
                    NISSA,
                    Card::Forest,
                    Card::Forest,
                    Card::Forest,
                    Card::Forest,
                    Card::Forest,
                    Card::Forest,
                    Card::Forest,
                ],
            )
            .hand(P0, &[Card::Explore, Card::Forest])
            .library(P0, &[Card::Forest, Card::Forest, Card::Forest])
            .library(P1, &[Card::Plains, Card::Plains])
            .actions(&[
                ME.casts(Card::Explore),
                Resolve,
                ME.plays(Card::Forest),
                Resolve,
                ME.has_loyalty(SAGE_ANIMIST, 3),
            ]),
        Scenario::new("stolen Nissa returns transformed under her owner's control")
            .interaction(&[Card::MindControl])
            .at(2, P1, TurnStep::PrecombatMain)
            .battlefield(P0, &[NISSA])
            .battlefield(P1, &[Card::Island; 6])
            .hand(P1, &[Card::MindControl, Card::Island])
            .library(P0, &[Card::Forest, Card::Forest])
            .library(P1, &[Card::Island, Card::Island])
            .actions(&[
                THEM.casts(Card::MindControl),
                Resolve,
                THEM.plays(Card::Island),
                Resolve,
                ME.has_loyalty(SAGE_ANIMIST, 3),
                THEM.controls(SAGE_ANIMIST, 0),
            ]),
        Scenario::new("+1 puts a revealed land card onto the battlefield")
            .permanents(
                P0,
                &[Permanent::new(NISSA)
                    .transformed()
                    .counters(CounterKind::Loyalty, 3)],
            )
            .library(P0, &[Card::Forest, Card::Plains])
            .library(P1, &[Card::Plains, Card::Plains])
            .actions(&[
                ME.activates(SAGE_ANIMIST, 0), // +1
                Resolve,
                ME.has_loyalty(SAGE_ANIMIST, 4),
                ME.controls(Card::Forest, 1),
                ME.has_cards(Zone::Hand, 0),
            ]),
        Scenario::new("+1 puts a revealed nonland card into hand")
            .permanents(
                P0,
                &[Permanent::new(NISSA)
                    .transformed()
                    .counters(CounterKind::Loyalty, 3)],
            )
            .library(P0, &[Card::GrizzlyBears, Card::Plains])
            .library(P1, &[Card::Plains, Card::Plains])
            .actions(&[
                ME.activates(SAGE_ANIMIST, 0), // +1
                Resolve,
                ME.has_loyalty(SAGE_ANIMIST, 4),
                ME.has(Zone::Hand, Card::GrizzlyBears, 1),
                ME.controls(Card::GrizzlyBears, 0),
            ]),
        Scenario::new("+1 with an empty library does neither")
            .permanents(
                P0,
                &[Permanent::new(NISSA)
                    .transformed()
                    .counters(CounterKind::Loyalty, 3)],
            )
            .library(P0, &[])
            .library(P1, &[Card::Plains, Card::Plains])
            .actions(&[
                ME.activates(SAGE_ANIMIST, 0), // +1
                Resolve,
                ME.has_loyalty(SAGE_ANIMIST, 4),
                ME.has_cards(Zone::Hand, 0),
                ME.controls(Card::Forest, 0),
            ]),
        Scenario::new("-2 creates legendary 4/4 green Elemental token Ashaya")
            .permanents(
                P0,
                &[Permanent::new(NISSA)
                    .transformed()
                    .counters(CounterKind::Loyalty, 3)],
            )
            .library(P0, &[Card::Forest, Card::Forest])
            .library(P1, &[Card::Plains, Card::Plains])
            .actions(&[
                ME.activates(SAGE_ANIMIST, 1), // -2
                Resolve,
                ME.has_loyalty(SAGE_ANIMIST, 1),
                ME.token_pt(ASHAYA_NAME, 4, 4),
            ]),
        Scenario::new("-7 allows zero targets")
            .permanents(
                P0,
                &[
                    Permanent::new(NISSA)
                        .transformed()
                        .counters(CounterKind::Loyalty, 7),
                    Permanent::new(Card::Forest).tapped(),
                ],
            )
            .library(P0, &[Card::Forest, Card::Forest])
            .library(P1, &[Card::Plains, Card::Plains])
            .actions(&[
                ME.activates(SAGE_ANIMIST, 2), // -7
                ME.target_count(0),
                Resolve,
                ME.has(Zone::Graveyard, NISSA, 1),
                ME.tapped(Card::Forest, 1),
                ME.creature(Card::Forest, false),
            ]),
        Scenario::new("-7 untaps and animates lands permanently across turns")
            .permanents(
                P0,
                &[
                    Permanent::new(NISSA)
                        .transformed()
                        .counters(CounterKind::Loyalty, 7),
                    Permanent::new(Card::Forest).tapped(),
                ],
            )
            .library(P0, &[Card::Forest, Card::Forest, Card::Forest])
            .library(P1, &[Card::Plains, Card::Plains, Card::Plains])
            .actions(&[
                ME.activates(SAGE_ANIMIST, 2), // -7
                ME.target_count(1),
                Resolve,
                ME.tapped(Card::Forest, 0),
                ME.creature(Card::Forest, true),
                ME.has_subtype(Card::Forest, Subtype::Elemental, true),
                ME.has_subtype(Card::Forest, Subtype::Forest, true),
                ME.pt(Card::Forest, 6, 6),
                ME.passes(),
                ME.done_attacking(),
                advance_to(3, TurnStep::PrecombatMain),
                ME.creature(Card::Forest, true),
                ME.pt(Card::Forest, 6, 6),
            ]),
        Scenario::new("-7 animates an already animated land to 6/6")
            .permanents(
                P0,
                &[
                    Permanent::new(NISSA)
                        .transformed()
                        .counters(CounterKind::Loyalty, 7),
                    Permanent::new(Card::DryadArbor).tapped(),
                ],
            )
            .library(P0, &[Card::Forest, Card::Forest])
            .library(P1, &[Card::Plains, Card::Plains])
            .actions(&[
                ME.activates(SAGE_ANIMIST, 2), // -7
                ME.target_count(1),
                Resolve,
                ME.tapped(Card::DryadArbor, 0),
                ME.creature(Card::DryadArbor, true),
                ME.has_subtype(Card::DryadArbor, Subtype::Elemental, true),
                ME.has_subtype(Card::DryadArbor, Subtype::Forest, true),
                ME.pt(Card::DryadArbor, 6, 6),
            ]),
        Scenario::new("-7 still animates remaining legal target after one is removed")
            .interaction(&[Card::Boomerang])
            .permanents(
                P0,
                &[
                    Permanent::new(NISSA)
                        .transformed()
                        .counters(CounterKind::Loyalty, 7),
                    Permanent::new(Card::Forest).tapped(),
                    Permanent::new(Card::Mountain).tapped(),
                ],
            )
            .hand(P1, &[Card::Boomerang])
            .battlefield(P1, &[Card::Island; 2])
            .library(P0, &[Card::Forest, Card::Forest])
            .library(P1, &[Card::Island, Card::Island])
            .actions(&[
                ME.activates(SAGE_ANIMIST, 2), // -7
                ME.target_count(2),
                ME.targets(Card::Forest),
                ME.targets(Card::Mountain),
                THEM.casts(Card::Boomerang),
                THEM.targets(Card::Mountain),
                stack(0),
                ME.has(Zone::Hand, Card::Mountain, 1),
                ME.tapped(Card::Forest, 0),
                ME.creature(Card::Forest, true),
                ME.pt(Card::Forest, 6, 6),
            ]),
    ];
}
