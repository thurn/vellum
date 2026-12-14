//! Static command specifications: [`CommandSpec`], [`ArgSpec`], [`FlagSpec`], [`ArgKind`],
//! [`ObjectFilter`], [`Scope`], and [`Tier`].

/// Where a console command can run.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Scope {
    /// Needs a live or saved game.
    Game,
    /// Needs the live client.
    Client,
    /// Needs neither a game nor a client.
    Process,
}

/// Visibility tier of a console command.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Tier {
    /// Available in all builds.
    Player,
    /// Registered only in `tools` builds.
    Tools,
}

/// Which objects an [`ArgKind::Object`] argument accepts and completes from.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum ObjectFilter {
    /// Any visible object in the current view.
    Any,
    /// Permanents on the battlefield.
    Battlefield,
    /// Any spell or ability currently on the stack.
    Stack,
    /// Triggered abilities currently on the stack.
    StackTrigger,
    /// Objects in the current view plus hidden zones the console may inspect for edits.
    Editable,
}

/// The grammar type of a positional argument or flag value.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ArgKind {
    /// One of a fixed set of keywords.
    Keyword(&'static [&'static str]),
    /// A signed integer within the inclusive range `min..=max`.
    Int { min: i64, max: i64 },
    /// A reference to a game object (`Card`, `Card#n`, or `@id`).
    Object(ObjectFilter),
    /// A player name (`you`, `opponent`, `opponent-k`).
    Player,
    /// A Magic zone name (`library`, `hand`, `battlefield`, `graveyard`, `exile`, `stack`,
    /// `sideboard`, `command`).
    Zone,
    /// A counter kind name (such as `+1/+1`, `loyalty`, or `charge`).
    CounterKind,
    /// A candidate of the currently open decision, by label or index.
    Candidate,
    /// A card name from the card store.
    Card,
    /// A save file name.
    Save,
    /// A decision or turn checkpoint index from the replay.
    Checkpoint,
    /// Free text, path, or action string.
    Text,
}

/// Specification of one positional argument.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ArgSpec {
    pub name: &'static str,
    pub kind: ArgKind,
    pub optional: bool,
}

/// Specification of one `--flag` option.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct FlagSpec {
    /// Flag name without the leading `--`.
    pub name: &'static str,
    /// `Some(kind)` if the flag takes a value, `None` for a boolean switch.
    pub value: Option<ArgKind>,
    pub summary: &'static str,
}

/// Complete declarative specification of a console command.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CommandSpec {
    /// Command name, either `"verb"` or `"verb subverb"`.
    pub name: &'static str,
    pub summary: &'static str,
    pub args: &'static [ArgSpec],
    pub flags: &'static [FlagSpec],
    pub scope: Scope,
    pub tier: Tier,
}

impl CommandSpec {
    /// The leading verb of this command.
    pub fn verb(&self) -> &'static str {
        self.name
            .split_once(' ')
            .map_or(self.name, |(verb, _)| verb)
    }

    /// The optional subverb of this command, if `name` has two words.
    pub fn subverb(&self) -> Option<&'static str> {
        self.name.split_once(' ').map(|(_, sub)| sub)
    }

    /// Formats a short usage synopsis, such as `move <object> <zone> [--top] [--bottom]`.
    pub fn usage(&self) -> String {
        let mut out = String::from(self.name);
        for arg in self.args {
            out.push(' ');
            if arg.optional {
                out.push('[');
                out.push('<');
                out.push_str(arg.name);
                out.push('>');
                out.push(']');
            } else {
                out.push('<');
                out.push_str(arg.name);
                out.push('>');
            }
        }
        for flag in self.flags {
            out.push_str(" [--");
            out.push_str(flag.name);
            if flag.value.is_some() {
                out.push_str(" <value>");
            }
            out.push(']');
        }
        out
    }
}
