//! A YAML document as a value, read the way a cluster's API server reads a manifest: a mapping
//! key given twice keeps its last value (`story:translate-kubernetes-round-3`, N15). Each
//! duplicate is returned by its path (`spec.replicas`, `spec.template.spec.containers[0].env`), so
//! the translator lists it as a loss and goes on.

use std::cell::RefCell;
use std::fmt;

use serde::de::{self, DeserializeSeed, EnumAccess, MapAccess, SeqAccess, VariantAccess, Visitor};
use serde_norway::value::{Tag, TaggedValue};
use serde_norway::{Mapping, Value};

/// Every document of a text: its value and the paths of its duplicate keys.
pub fn documents(text: &str) -> Result<Vec<(Value, Vec<String>)>, String> {
    let mut out = Vec::new();
    for de in serde_norway::Deserializer::from_str(text) {
        let dups = RefCell::new(Vec::new());
        let v = Seed {
            dups: &dups,
            path: String::new(),
        }
        .deserialize(de)
        .map_err(|e| e.to_string())?;
        out.push((v, dups.into_inner()));
    }
    Ok(out)
}

struct Seed<'a> {
    dups: &'a RefCell<Vec<String>>,
    path: String,
}

impl Seed<'_> {
    fn at(&self, step: &str) -> Self {
        Seed {
            dups: self.dups,
            path: if self.path.is_empty() || step.starts_with('[') {
                format!("{}{step}", self.path)
            } else {
                format!("{}.{step}", self.path)
            },
        }
    }
}

impl<'de> DeserializeSeed<'de> for Seed<'_> {
    type Value = Value;

    fn deserialize<D: de::Deserializer<'de>>(self, d: D) -> Result<Value, D::Error> {
        d.deserialize_any(self)
    }
}

impl<'de> Visitor<'de> for Seed<'_> {
    type Value = Value;

    fn expecting(&self, f: &mut fmt::Formatter) -> fmt::Result {
        f.write_str("any YAML value")
    }

    fn visit_bool<E>(self, b: bool) -> Result<Value, E> {
        Ok(Value::Bool(b))
    }

    fn visit_i64<E>(self, i: i64) -> Result<Value, E> {
        Ok(Value::Number(i.into()))
    }

    fn visit_u64<E>(self, u: u64) -> Result<Value, E> {
        Ok(Value::Number(u.into()))
    }

    fn visit_f64<E>(self, f: f64) -> Result<Value, E> {
        Ok(Value::Number(f.into()))
    }

    fn visit_str<E>(self, s: &str) -> Result<Value, E> {
        Ok(Value::String(s.to_owned()))
    }

    fn visit_string<E>(self, s: String) -> Result<Value, E> {
        Ok(Value::String(s))
    }

    fn visit_unit<E>(self) -> Result<Value, E> {
        Ok(Value::Null)
    }

    fn visit_none<E>(self) -> Result<Value, E> {
        Ok(Value::Null)
    }

    fn visit_some<D: de::Deserializer<'de>>(self, d: D) -> Result<Value, D::Error> {
        d.deserialize_any(self)
    }

    fn visit_seq<A: SeqAccess<'de>>(self, mut a: A) -> Result<Value, A::Error> {
        let mut out = Vec::new();
        while let Some(v) = a.next_element_seed(self.at(&format!("[{}]", out.len())))? {
            out.push(v);
        }
        Ok(Value::Sequence(out))
    }

    fn visit_map<A: MapAccess<'de>>(self, mut a: A) -> Result<Value, A::Error> {
        let mut m = Mapping::new();
        while let Some(k) = a.next_key::<Value>()? {
            let step = match &k {
                Value::String(s) => s.clone(),
                other => serde_norway::to_string(other)
                    .map(|t| t.trim().to_owned())
                    .unwrap_or_default(),
            };
            let seed = self.at(&step);
            let path = seed.path.clone();
            let v = a.next_value_seed(seed)?;
            if m.insert(k, v).is_some() {
                self.dups.borrow_mut().push(path);
            }
        }
        Ok(Value::Mapping(m))
    }

    fn visit_enum<A: EnumAccess<'de>>(self, a: A) -> Result<Value, A::Error> {
        let (tag, contents) = a.variant::<String>()?;
        let value = contents.newtype_variant_seed(self)?;
        Ok(Value::Tagged(Box::new(TaggedValue {
            tag: Tag::new(tag),
            value,
        })))
    }
}
