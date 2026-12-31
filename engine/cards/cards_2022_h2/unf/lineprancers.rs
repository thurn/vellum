// Generated from the card store by `just card header`: notes go below the end marker.
//! Lineprancers {1}{G}
//! Creature — Centaur Performer, 2/2
//!
//! When Lineprancers enters, you get {TK}{TK}, then you may put a power and toughness sticker on a
//! creature you own.
//! {3}{G}: Target creature you don't control blocks target creature you control with a power and
//! toughness sticker on it other than Lineprancers this turn if able.
// End of the generated card header.
// Provisional (proof, oracle-gap, rulings, ui): `just set debt` says what is left to settle.

use crate::prelude::*;

pub static CARD: CardDef = Printed::Lineprancers
    .abilities(&[
        when_enters(&sequence(&[
            add_player_counters(you(), CounterKind::Ticket, 2),
            may_put_sticker_of(
                StickerKind::PowerToughness,
                permanents(Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Owned(&Players::You),
                ])),
            ),
        ])),
        Ability::activated(Cost::mana(mana("{3}{G}")))
            .targeting(&[
                TargetSpec::permanent(Filter::All(&[
                    Filter::Types(Types::CREATURE),
                    Filter::Not(&Filter::Whose(&Players::You)),
                ])),
                TargetSpec::one(
                    TargetKind::Permanent,
                    Filter::All(&[
                        Filter::Types(Types::CREATURE),
                        Filter::Whose(&Players::You),
                        Filter::Stickered(Some(StickerKind::PowerToughness)),
                    ]),
                )
                .other(),
            ])
            .effect(&change_rule(
                &RuleChange {
                    players: Players::You,
                    what: Governed::BlocksIfAble {
                        blockers: target(),
                        attackers: nth_target(1),
                    },
                    when: When::AsUsual,
                },
                Duration::EndOfTurn,
            )),
    ])
    .card();

#[cfg(feature = "scenarios")]
pub mod scenarios {
    use crate::prelude::*;

    /// "Eldrazi Guacamole Tightrope", whose first power and toughness is 1/4 for two tickets.
    const SHEETS: &[vellum_card::SheetId] = &[vellum_card::SheetId::new(1)];
    const BEARS: &str = Card::GrizzlyBears;
    const GIANT: &str = Card::HillGiant;
    const LANDS: &[&str] = &[
        BEARS,
        Card::Forest,
        Card::Forest,
        Card::Forest,
        Card::Forest,
        Card::Forest,
        Card::Forest,
    ];

    pub const SCENARIOS: &[Scenario] = &[
        Scenario::new("a creature must block the other creature with a size sticker")
            .hand(P0, &[Card::Lineprancers])
            .battlefield(P0, LANDS)
            .battlefield(P1, &[GIANT])
            .sticker_sheets(P0, SHEETS)
            .actions(&[
                ME.casts(Card::Lineprancers),
                Resolve,
                Resolve,
                ME.picks_up_to(BEARS),
                ME.puts_sticker(0, 8),
                ME.pt(BEARS, 1, 4),
                ME.player_counters(CounterKind::Ticket, 0),
                // Each target has one legal creature and nothing answers, so the ability
                // resolves unasked.
                ME.activates(Card::Lineprancers, 1),
                ME.attacks_with(BEARS),
                advance_to(1, TurnStep::EndOfCombat),
                THEM.life(20),
            ]),
        Scenario::new("Lineprancers can't be the stickered creature that must be blocked")
            .hand(P0, &[Card::Lineprancers, Card::Forest])
            .battlefield(P0, LANDS)
            .battlefield(P1, &[GIANT])
            .sticker_sheets(P0, SHEETS)
            .actions(&[
                ME.casts(Card::Lineprancers),
                Resolve,
                Resolve,
                ME.picks_up_to(Card::Lineprancers),
                ME.puts_sticker(0, 8),
                ME.pt(Card::Lineprancers, 1, 4),
                ME.can_activate(Card::Lineprancers, false),
            ]),
    ];
}
