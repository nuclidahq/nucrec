//! Shared description of physics models.
//!
//! Each physics trait (level density, optical potential, …) lives in its own crate. This module
//! holds what all of them share:
//!
//! - [`Model`]: the super-trait of every physics model trait. A model tells what it is
//!   ([`ModelInfo`]) and which parameter values it uses ([`ParameterSet`]).
//! - [`ModelInfo`]: static metadata (kind, id, name, reference, parameter list). It is used by
//!   `nuclide models`, by the config layer to check input, and by UQ to know what to sample.
//! - [`Catalog`]: a list of available models with unique ids. Each model crate adds its own
//!   models; nothing here knows the concrete models (ADR 0012).

use crate::error::CoreError;
use crate::parameter::ParameterSet;
use serde::Serialize;
use std::fmt;

/// The physics role of a model: which trait it implements.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize)]
#[serde(rename_all = "kebab-case")]
#[non_exhaustive]
pub enum ModelKind {
    /// Nuclear level density ρ(Ex, J, π).
    LevelDensity,
}

impl ModelKind {
    /// Machine name, e.g. `"level-density"`.
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::LevelDensity => "level-density",
        }
    }
}

impl fmt::Display for ModelKind {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

/// Description of one model parameter.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub struct ParameterSpec {
    /// Name, as used in config files and in [`ParameterSet`].
    pub name: &'static str,
    /// Unit, or `""` for a dimensionless parameter.
    pub unit: &'static str,
    /// Short meaning.
    pub description: &'static str,
}

/// Static description of a model.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub struct ModelInfo {
    /// Physics role.
    pub kind: ModelKind,
    /// Short unique id, e.g. `"ctm"`. Used in config files.
    pub id: &'static str,
    /// Full name.
    pub name: &'static str,
    /// Main literature reference.
    pub reference: &'static str,
    /// The parameters, in order.
    pub parameters: &'static [ParameterSpec],
}

impl ModelInfo {
    /// Check that `set` has exactly the parameters of this model, with the right units.
    ///
    /// Value ranges are checked by the model itself.
    ///
    /// # Errors
    /// [`CoreError::UnknownParameter`], [`CoreError::MissingParameter`] or
    /// [`CoreError::ParameterUnit`].
    pub fn check(&self, set: &ParameterSet) -> Result<(), CoreError> {
        if let Some(p) = set
            .iter()
            .find(|p| self.parameters.iter().all(|s| s.name != p.name))
        {
            return Err(CoreError::UnknownParameter {
                model: self.id,
                name: p.name.clone(),
                valid: self
                    .parameters
                    .iter()
                    .map(|s| s.name)
                    .collect::<Vec<_>>()
                    .join(", "),
            });
        }
        for spec in self.parameters {
            let p = set.get(spec.name).ok_or(CoreError::MissingParameter {
                model: self.id,
                name: spec.name,
            })?;
            if p.unit != spec.unit {
                return Err(CoreError::ParameterUnit {
                    model: self.id,
                    name: spec.name,
                    expected: spec.unit,
                    found: p.unit.clone(),
                });
            }
        }
        Ok(())
    }
}

/// Common part of every physics model trait.
pub trait Model {
    /// Static description of the model.
    fn info(&self) -> &'static ModelInfo;

    /// The parameter values this instance uses.
    fn parameters(&self) -> &ParameterSet;
}

/// A list of available models with unique ids.
#[derive(Debug, Clone, Default)]
pub struct Catalog {
    models: Vec<&'static ModelInfo>,
}

impl Catalog {
    /// A catalog from model descriptions. The order is kept.
    ///
    /// # Errors
    /// [`CoreError::DuplicateName`] if two models have the same id.
    pub fn new(models: &[&'static ModelInfo]) -> Result<Self, CoreError> {
        let mut out: Vec<&'static ModelInfo> = Vec::new();
        for &m in models {
            if out.iter().any(|o| o.id == m.id) {
                return Err(CoreError::DuplicateName {
                    what: "model",
                    name: m.id.to_owned(),
                });
            }
            out.push(m);
        }
        Ok(Self { models: out })
    }

    /// The model with this id, if there is one.
    pub fn get(&self, id: &str) -> Option<&'static ModelInfo> {
        self.models.iter().copied().find(|m| m.id == id)
    }

    /// All models, in order.
    pub fn iter(&self) -> impl Iterator<Item = &'static ModelInfo> + '_ {
        self.models.iter().copied()
    }

    /// The models of one kind, in order.
    pub fn of_kind(&self, kind: ModelKind) -> impl Iterator<Item = &'static ModelInfo> + '_ {
        self.iter().filter(move |m| m.kind == kind)
    }

    /// Number of models.
    pub fn len(&self) -> usize {
        self.models.len()
    }

    /// True if there are no models.
    pub fn is_empty(&self) -> bool {
        self.models.is_empty()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::parameter::{Parameter, Uncertain};

    const SPECS: [ParameterSpec; 2] = [
        ParameterSpec {
            name: "a",
            unit: "MeV",
            description: "first",
        },
        ParameterSpec {
            name: "b",
            unit: "",
            description: "second",
        },
    ];
    static ONE: ModelInfo = ModelInfo {
        kind: ModelKind::LevelDensity,
        id: "one",
        name: "Model one",
        reference: "Ref. 1",
        parameters: &SPECS,
    };
    static TWO: ModelInfo = ModelInfo {
        kind: ModelKind::LevelDensity,
        id: "two",
        name: "Model two",
        reference: "Ref. 2",
        parameters: &[],
    };
    static ONE_AGAIN: ModelInfo = ModelInfo {
        name: "Another model one",
        ..ONE
    };

    fn p(name: &str, unit: &str) -> Parameter {
        Parameter::new(name, Uncertain::exact(1.0).unwrap(), unit, "test")
    }

    fn set(items: Vec<Parameter>) -> ParameterSet {
        ParameterSet::new(items).unwrap()
    }

    #[test]
    fn kind_names() {
        assert_eq!(ModelKind::LevelDensity.as_str(), "level-density");
        assert_eq!(ModelKind::LevelDensity.to_string(), "level-density");
        assert_eq!(
            serde_json::to_string(&ModelKind::LevelDensity).unwrap(),
            "\"level-density\""
        );
    }

    #[test]
    fn check_accepts_exact_match_in_any_order() {
        ONE.check(&set(vec![p("b", ""), p("a", "MeV")])).unwrap();
        TWO.check(&ParameterSet::default()).unwrap();
    }

    #[test]
    fn check_reports_unknown_missing_and_unit() {
        let err = ONE
            .check(&set(vec![p("a", "MeV"), p("b", ""), p("c", "")]))
            .unwrap_err();
        assert_eq!(
            err,
            CoreError::UnknownParameter {
                model: "one",
                name: "c".into(),
                valid: "a, b".into()
            }
        );

        let err = ONE.check(&set(vec![p("a", "MeV")])).unwrap_err();
        assert_eq!(
            err,
            CoreError::MissingParameter {
                model: "one",
                name: "b"
            }
        );

        let err = ONE
            .check(&set(vec![p("a", "keV"), p("b", "")]))
            .unwrap_err();
        assert_eq!(
            err,
            CoreError::ParameterUnit {
                model: "one",
                name: "a",
                expected: "MeV",
                found: "keV".into()
            }
        );
    }

    #[test]
    fn catalog_lookup_and_filter() {
        let cat = Catalog::new(&[&ONE, &TWO]).unwrap();
        assert_eq!(cat.len(), 2);
        assert!(!cat.is_empty());
        assert_eq!(cat.get("two").unwrap().name, "Model two");
        assert!(cat.get("three").is_none());
        let ids: Vec<_> = cat.iter().map(|m| m.id).collect();
        assert_eq!(ids, ["one", "two"]);
        assert_eq!(cat.of_kind(ModelKind::LevelDensity).count(), 2);
        assert!(Catalog::default().is_empty());
    }

    #[test]
    fn catalog_rejects_duplicate_ids() {
        let err = Catalog::new(&[&ONE, &TWO, &ONE_AGAIN]).unwrap_err();
        assert_eq!(
            err,
            CoreError::DuplicateName {
                what: "model",
                name: "one".into()
            }
        );
    }

    #[test]
    fn info_serializes_with_parameters() {
        let v = serde_json::to_value(ONE).unwrap();
        assert_eq!(v["kind"], "level-density");
        assert_eq!(v["id"], "one");
        assert_eq!(v["parameters"][0]["unit"], "MeV");
        assert_eq!(v["parameters"][1]["description"], "second");
    }

    /// A minimal implementation, to check that the trait is object safe and usable.
    struct Dummy(ParameterSet);
    impl Model for Dummy {
        fn info(&self) -> &'static ModelInfo {
            &TWO
        }
        fn parameters(&self) -> &ParameterSet {
            &self.0
        }
    }

    #[test]
    fn model_trait_is_object_safe() {
        let m: Box<dyn Model> = Box::new(Dummy(ParameterSet::default()));
        assert_eq!(m.info().id, "two");
        assert!(m.parameters().is_empty());
    }
}
