//! A prompt's state as text, for the hand-written expectations of tests and anyone
//! debugging. It says what the screen shows: the title, the shape's state, the marks and the
//! buttons. It leaves out the revision, which counts clicks.
//!
//! ```text
//! pick search: Search
//! tray #31 #32 #40
//! picked 1 of 0..2: #32
//! eligible #31 #40
//! selected #32
//! confirm[Find 1/2]* decline[Find Nothing]
//! ```
//!
//! The first line is the shape, the purpose and the title. Then the shape's own lines, none
//! where the session holds no state for the prompt:
//!
//! ```text
//! tray #31 #32                      pick: the cards laid out, if any
//! picked 1 of 0..2: #32             pick: how many of how few to how many, and which
//! warned #5                         pick: those it asks about before it answers with them
//! order a2 a1 #7                    order: first to last
//! pile bottom "Bottom": #31         split: a pile, the top first
//! pile hand "Hand" exactly 2 closed: #32 #33
//! about ability 1                   any shape: the ability it is about, by its place on the stack
//! about #12                         yes or no, mode, catalog: the cards it is about, if any
//! number 2 of 0 1 2 3 ({2}{U})      number: the value, the values, what it means
//! catalog White | Blue* | Black     catalog: the entries, the chosen one starred
//! divide 5, 2 left: #4=2 #6=1       divide: the amount, what is left, each share
//! pay {3}{U}, {1} left              pay: the cost and what is still to pay
//! declare attack: #4>opponent #6>#20
//! aiming #8                         declare: the pairs, then those awaiting an aim
//! declare attack, no lines: #4>opponent       no line is drawn for a pair
//! ```
//!
//! Then a line for each mark in use, in the list's order, with what carries it: cards by slot,
//! then abilities, then players. Last the buttons, in their order: each is its id and its
//! label, in brackets when it can be clicked and in parentheses when not, with a star on the
//! primary one; a caption follows its label after a bar (`decline[Next | To Main 2]*`). An
//! answer offered as a button has its candidate's index for an id. A card is
//! `#` and its slot, an ability `a` and its number, a player `you` or `opponent`, as in a
//! script's text.
//!
//! Wording prints as a view carries it: a literal as its text, and a message by id with its
//! arguments, as `prompt-discard-cards(count=2)`, since the formatter that words it lives in
//! the client.

use std::fmt::{self, Display, Formatter, Write as _};

use vellum_messages::{Arg, Msg};

use super::{
    ButtonId, CostSymbol, Marked, ObjectId, Pile, PromptButton, PromptView, ShapeBody, shape_name,
};
use crate::protocol::Side;
use crate::script::{Mark, Subject, wire};

/// Things separated by spaces, each after a space.
struct Each<I>(I);

impl<I: Iterator + Clone> Display for Each<I>
where
    I::Item: Display,
{
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        self.0.clone().try_for_each(|item| write!(f, " {item}"))
    }
}

/// A message as this text writes it: a literal as its text, and a message as its id with its
/// arguments in parentheses, `prompt-discard-cards(count=2)`. Error messages and tests that
/// have no formatter print wording with it too.
pub struct MsgText<'a>(pub &'a Msg);

impl Display for MsgText<'_> {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        match self.0 {
            Msg::Literal(text) => return f.write_str(text),
            Msg::Id(id, _) => f.write_str(id.as_str())?,
            Msg::Module(message) => write!(f, "{}:{}", message.module, message.id)?,
        }
        let mut args = self.0.arguments().peekable();
        if args.peek().is_none() {
            return Ok(());
        }
        f.write_char('(')?;
        for (i, (name, arg)) in args.enumerate() {
            let comma = if i == 0 { "" } else { ", " };
            write!(f, "{comma}{name}=")?;
            match arg {
                Arg::Number(number) => write!(f, "{number}")?,
                Arg::Text(text) => write!(f, "{text:?}")?,
                Arg::Msg(msg) => write!(f, "{}", MsgText(msg))?,
            }
        }
        f.write_char(')')
    }
}

/// A card by its slot.
struct Card(u16);

impl Display for Card {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        write!(f, "#{}", self.0)
    }
}

fn cards(ids: &[ObjectId]) -> Each<impl Iterator<Item = Card> + Clone + '_> {
    Each(ids.iter().map(|id| Card(id.0)))
}

/// Where a subject sorts in a mark's line: cards by slot, then abilities, then players.
fn rank(subject: Subject) -> (u8, u32) {
    match subject {
        Subject::Object { slot } => (0, slot.0.into()),
        Subject::Ability { id } => (1, id),
        Subject::Player { player } => (2, u32::from(player == Side::OPPONENT)),
    }
}

impl Display for PromptView {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        let PromptView {
            purpose,
            title,
            marks,
            buttons,
            body,
            about_ability,
            ..
        } = self;
        let purpose = purpose.name();
        writeln!(
            f,
            "{} {purpose}: {}",
            shape_name(self.shape()),
            MsgText(title)
        )?;
        if let Some(place) = about_ability {
            writeln!(f, "about ability {place}")?;
        }
        write!(f, "{body}")?;
        for &mark in Mark::ALL {
            let mut on: Vec<Subject> = marks
                .iter()
                .filter(|m| m.mark == mark)
                .map(|&Marked { on, .. }| on)
                .collect();
            if on.is_empty() {
                continue;
            }
            on.sort_by_key(|&s| rank(s));
            writeln!(f, "{}{}", mark.name(), Each(on.iter()))?;
        }
        if !buttons.is_empty() {
            for (i, button) in buttons.iter().enumerate() {
                write!(f, "{}{button}", if i == 0 { "" } else { " " })?;
            }
            f.write_str("\n")?;
        }
        Ok(())
    }
}

impl Display for PromptButton {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        let (open, close) = if self.enabled { ('[', ']') } else { ('(', ')') };
        match self.id {
            ButtonId::Confirm => f.write_str("confirm")?,
            ButtonId::Decline => f.write_str("decline")?,
            ButtonId::Cancel => f.write_str("cancel")?,
            ButtonId::Back => f.write_str("back")?,
            ButtonId::Auto => f.write_str("auto")?,
            ButtonId::PassOn => f.write_str("passOn")?,
            ButtonId::ShowZone { player, zone } => {
                let zone = format!("{zone:?}").to_ascii_lowercase();
                write!(f, "{zone}{player:?}")?;
            }
            ButtonId::Option { index } => write!(f, "{index}")?,
            ButtonId::Unpick { index } => write!(f, "unpick{index}")?,
            ButtonId::Ability { nth } => write!(f, "ability{nth}")?,
            ButtonId::Face { face } => write!(f, "face{face}")?,
        }
        f.write_char(open)?;
        write!(f, "{}", MsgText(&self.label))?;
        if !self.caption.is_empty() {
            write!(f, " | {}", MsgText(&self.caption))?;
        }
        f.write_char(close)?;
        if self.primary {
            f.write_str("*")?;
        }
        Ok(())
    }
}

impl Display for ShapeBody {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        match self {
            ShapeBody::Pick {
                tray,
                least,
                most,
                picked,
                warned,
                blocked,
                aim: _,
            } => {
                if !tray.is_empty() {
                    writeln!(f, "tray{}", cards(tray))?;
                }
                write!(f, "picked {} of ", picked.len())?;
                if least == most {
                    write!(f, "{most}")?;
                } else {
                    write!(f, "{least}..{most}")?;
                }
                if !picked.is_empty() {
                    write!(f, ":{}", Each(picked.iter()))?;
                }
                f.write_str("\n")?;
                if !warned.is_empty() {
                    writeln!(f, "warned{}", Each(warned.iter()))?;
                }
                if !blocked.is_empty() {
                    writeln!(f, "blocked{}", cards(blocked))?;
                }
                Ok(())
            }
            ShapeBody::Order { items } => writeln!(f, "order{}", Each(items.iter())),
            ShapeBody::Split { piles } => piles.iter().try_for_each(|pile| write!(f, "{pile}")),
            ShapeBody::Mode { piles, .. } if !piles.is_empty() => {
                piles.iter().try_for_each(|pile| write!(f, "{pile}"))
            }
            ShapeBody::YesNo { about, .. } | ShapeBody::Mode { about, .. } => {
                if about.is_empty() {
                    Ok(())
                } else {
                    writeln!(f, "about{}", cards(about))
                }
            }
            ShapeBody::Number { .. } => number(f, self),
            ShapeBody::Catalog {
                entries,
                about,
                chosen,
                ..
            } => catalog(f, entries, about, *chosen),
            ShapeBody::Divide {
                total,
                left,
                shares,
            } => {
                write!(f, "divide {total}, {left} left:")?;
                for share in shares {
                    write!(f, " {}={}", share.on, share.amount)?;
                }
                f.write_str("\n")
            }
            ShapeBody::Pay { cost, left } => {
                writeln!(f, "pay {}, {} left", MsgText(cost), MsgText(left))
            }
            ShapeBody::Throw {
                mat,
                columns,
                sway,
                practice,
            } => {
                let mat = cards(mat);
                write!(f, "throw on{mat} in {columns} columns, sway {sway}, ")?;
                match practice {
                    Some(throws) => writeln!(f, "{throws} practice throws"),
                    None => writeln!(f, "unlimited practice"),
                }
            }
            ShapeBody::Declare {
                arrow,
                pairs,
                lined,
                aiming,
            } => {
                let lines = if *lined { "" } else { ", no lines" };
                write!(f, "declare {}{lines}:", arrow.name())?;
                for pair in pairs {
                    write!(f, " #{}>{}", pair.from.0, pair.to)?;
                }
                f.write_str("\n")?;
                if aiming.is_empty() {
                    Ok(())
                } else {
                    writeln!(f, "aiming{}", cards(aiming))
                }
            }
            ShapeBody::Candidates => Ok(()),
        }
    }
}

fn catalog(
    f: &mut Formatter<'_>,
    entries: &[Msg],
    about: &[ObjectId],
    chosen: Option<u16>,
) -> fmt::Result {
    if !about.is_empty() {
        writeln!(f, "about{}", cards(about))?;
    }
    f.write_str("catalog")?;
    for (i, entry) in entries.iter().enumerate() {
        let star = if chosen == u16::try_from(i).ok() {
            "*"
        } else {
            ""
        };
        let bar = if i == 0 { "" } else { " |" };
        write!(f, "{bar} {}{star}", MsgText(entry))?;
    }
    f.write_str("\n")
}

/// A number's body: its value among the values offered, what the value means, and its cost
/// symbol by symbol where it is drawn so.
fn number(f: &mut Formatter<'_>, body: &ShapeBody) -> fmt::Result {
    let ShapeBody::Number {
        values,
        range_max,
        value,
        detail,
        symbols,
    } = body
    else {
        return Ok(());
    };
    if let Some(max) = range_max {
        write!(f, "number {value} of 0..={max}")?;
    } else {
        write!(f, "number {value} of{}", Each(values.iter()))?;
    }
    if let Some(detail) = detail {
        write!(f, " ({})", MsgText(detail))?;
    }
    if !symbols.is_empty() {
        write!(f, " cost{}", Each(symbols.iter()))?;
    }
    f.write_str("\n")
}

/// A symbol of a cost drawn symbol by symbol: a Phyrexian symbol paid with life is marked
/// "=life", and one a click may not switch "!".
impl Display for CostSymbol {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        f.write_str(&self.symbol)?;
        if let Some(phyrexian) = self.phyrexian {
            if phyrexian.life {
                f.write_str("=life")?;
            }
            if !phyrexian.enabled {
                f.write_str("!")?;
            }
        }
        Ok(())
    }
}

impl Display for Pile {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        let place = self.place.map_or_else(|| "none".to_owned(), wire);
        write!(f, "pile {place} \"{}\"", MsgText(&self.label))?;
        if let Some(n) = self.exactly {
            write!(f, " exactly {n}")?;
        }
        if self.closed {
            f.write_str(" closed")?;
        }
        if self.face_down {
            f.write_str(" face down")?;
        }
        writeln!(f, ":{}", cards(&self.cards))
    }
}
