//! `Serialize` and `Deserialize` for `Msg` and `Arg`, behind the `serde` feature.
//!
//! A message is `{"id": "prompt-discard-cards", "args": {"count": 2}}`, with `args` left out
//! when it is empty. A literal is a bare string, so a view recorded before ids existed, whose
//! labels are strings, still reads. An argument is a number, a string (`Arg::Text`) or a nested
//! message; a nested literal is written `{"literal": "..."}` so that it does not read back as
//! text. A module message also carries a "module" field. Its id and argument names belong
//! only to that module.

use std::fmt;

use serde::de::{self, Deserializer, MapAccess, Visitor};
use serde::ser::{SerializeMap, Serializer};
use serde::{Deserialize, Serialize};

use crate::{Arg, ArgName, MessageId, ModuleMessage, Msg};

impl Serialize for Msg {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        let (module, id, empty) = match self {
            Msg::Literal(text) => return serializer.serialize_str(text),
            Msg::Id(id, args) => (None, id.as_str(), args.is_empty()),
            Msg::Module(message) => (
                Some(&message.module),
                message.id.as_str(),
                message.args.is_empty(),
            ),
        };
        let mut map = serializer.serialize_map(None)?;
        if let Some(module) = module {
            map.serialize_entry("module", module)?;
        }
        map.serialize_entry("id", id)?;
        if !empty {
            map.serialize_entry("args", &Args(self))?;
        }
        map.end()
    }
}

impl Serialize for Arg {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        match self {
            Arg::Number(number) => serializer.serialize_i64(*number),
            Arg::Text(text) => serializer.serialize_str(text),
            Arg::Msg(msg) => match &**msg {
                Msg::Literal(text) => {
                    let mut map = serializer.serialize_map(Some(1))?;
                    map.serialize_entry("literal", text)?;
                    map.end()
                }
                other => other.serialize(serializer),
            },
        }
    }
}

struct Args<'a>(&'a Msg);

impl Serialize for Args<'_> {
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        let mut map = serializer.serialize_map(None)?;
        for (name, arg) in self.0.arguments() {
            map.serialize_entry(name, arg)?;
        }
        map.end()
    }
}

impl<'de> Deserialize<'de> for Msg {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        deserializer.deserialize_any(MsgVisitor)
    }
}

impl<'de> Deserialize<'de> for Arg {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        deserializer.deserialize_any(ArgVisitor)
    }
}

struct MsgVisitor;

impl<'de> Visitor<'de> for MsgVisitor {
    type Value = Msg;

    fn expecting(&self, formatter: &mut fmt::Formatter) -> fmt::Result {
        formatter.write_str("a string or a message id with its arguments")
    }

    fn visit_str<E: de::Error>(self, text: &str) -> Result<Msg, E> {
        Ok(Msg::Literal(text.to_owned()))
    }

    fn visit_string<E: de::Error>(self, text: String) -> Result<Msg, E> {
        Ok(Msg::Literal(text))
    }

    fn visit_map<A: MapAccess<'de>>(self, map: A) -> Result<Msg, A::Error> {
        msg_from_map(map)
    }
}

/// A module can follow its id and arguments in the map. Only parse core names once we
/// know the entire address.
fn msg_from_map<'de, A: MapAccess<'de>>(mut map: A) -> Result<Msg, A::Error> {
    const FIELDS: &[&str] = &["module", "id", "args", "literal"];
    let mut module = None;
    let mut id = None;
    let mut args = None;
    let mut literal = None;
    while let Some(key) = map.next_key::<String>()? {
        match key.as_str() {
            "module" if module.is_none() => module = Some(map.next_value::<String>()?),
            "id" if id.is_none() => id = Some(map.next_value::<String>()?),
            "args" if args.is_none() => args = Some(map.next_value::<ArgList>()?.0),
            "literal" if literal.is_none() => literal = Some(map.next_value::<String>()?),
            other if FIELDS.contains(&other) => {
                return Err(de::Error::custom(format!("duplicate field {other}")));
            }
            other => return Err(de::Error::unknown_field(other, FIELDS)),
        }
    }
    let args = args.unwrap_or_default();
    match (module, id, literal) {
        (Some(module), Some(id), None) if !module.is_empty() && !id.is_empty() => {
            Ok(Msg::Module(Box::new(ModuleMessage { module, id, args })))
        }
        (None, Some(name), None) => {
            let id = MessageId::parse(&name)
                .ok_or_else(|| de::Error::custom(format!("unknown message id `{name}`")))?;
            let mut core = Vec::with_capacity(args.len());
            for (name, value) in args {
                let parsed = ArgName::parse(&name)
                    .ok_or_else(|| de::Error::custom(format!("unknown argument `{name}`")))?;
                core.push((parsed, value));
            }
            Ok(Msg::Id(id, core))
        }
        (None, None, Some(text)) if args.is_empty() => Ok(Msg::Literal(text)),
        _ => Err(de::Error::custom(
            "expected a core id, a module and local id, or a literal",
        )),
    }
}

struct ArgVisitor;

impl<'de> Visitor<'de> for ArgVisitor {
    type Value = Arg;

    fn expecting(&self, formatter: &mut fmt::Formatter) -> fmt::Result {
        formatter.write_str("a number, a string or a message")
    }

    fn visit_i64<E: de::Error>(self, number: i64) -> Result<Arg, E> {
        Ok(Arg::Number(number))
    }

    fn visit_u64<E: de::Error>(self, number: u64) -> Result<Arg, E> {
        i64::try_from(number)
            .map(Arg::Number)
            .map_err(|_| E::custom(format!("{number} does not fit an i64")))
    }

    fn visit_str<E: de::Error>(self, text: &str) -> Result<Arg, E> {
        Ok(Arg::Text(text.to_owned()))
    }

    fn visit_string<E: de::Error>(self, text: String) -> Result<Arg, E> {
        Ok(Arg::Text(text))
    }

    fn visit_map<A: MapAccess<'de>>(self, map: A) -> Result<Arg, A::Error> {
        msg_from_map(map).map(|msg| Arg::Msg(Box::new(msg)))
    }
}

struct ArgList(Vec<(String, Arg)>);

impl<'de> Deserialize<'de> for ArgList {
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        deserializer.deserialize_map(ArgListVisitor)
    }
}

struct ArgListVisitor;

impl<'de> Visitor<'de> for ArgListVisitor {
    type Value = ArgList;

    fn expecting(&self, formatter: &mut fmt::Formatter) -> fmt::Result {
        formatter.write_str("a map from argument names to values")
    }

    fn visit_map<A: MapAccess<'de>>(self, mut map: A) -> Result<ArgList, A::Error> {
        let mut args = Vec::new();
        while let Some(name) = map.next_key::<String>()? {
            args.push((name, map.next_value::<Arg>()?));
        }
        Ok(ArgList(args))
    }
}
