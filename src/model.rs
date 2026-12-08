use curie::Curie;
use horned_owl::model::{ArcStr, Build};
use pyo3::{inspect::PyStaticExpr, prelude::*, type_hint_union};

#[macro_use]
mod macros;
pub mod protocol;

mod annotation;
mod class_expression;
mod component;
mod data_range;
mod entity;
mod facet;
mod iri;
mod literal;
mod property_expression;
mod swrl;

pub use annotation::*;
pub use class_expression::*;
pub use component::*;
pub use data_range::*;
pub use entity::*;
pub use facet::*;
pub use iri::*;
pub use literal::*;
pub use property_expression::*;
pub use swrl::*;

/// Ontology input with prefix-aware string resolution and explicit
/// `(value, is_absolute)` tuples. Model `IRI` extraction intentionally does
/// not resolve prefixes, so it cannot replace this type.
#[derive(Debug, Clone)]
pub enum IRIParam {
    IRI(IRI),
    StrIri(String),
    Curie(Option<String>, String),
}

impl IRIParam {
    pub fn into_iri(
        self,
        prefix_mapping: &curie::PrefixMapping,
        build: &Build<ArcStr>,
    ) -> PyResult<horned_owl::model::IRI<ArcStr>> {
        match self {
            IRIParam::IRI(iri) => Ok(iri.into()),
            IRIParam::StrIri(s) => Ok(build.iri(s.clone()).into()),
            IRIParam::Curie(prefix, reference) => {
                if let Ok(expanded) =
                    prefix_mapping.expand_curie(&Curie::new(prefix.as_deref(), reference.as_str()))
                {
                    Ok(build.iri(expanded).into())
                } else {
                    Err(PyErr::new::<pyo3::exceptions::PyValueError, _>(format!(
                        "Cannot expand CURIE {}:{}",
                        prefix.as_deref().unwrap_or(""),
                        reference
                    )))
                }
            }
        }
    }
}

impl<'py> FromPyObject<'_, 'py> for IRIParam {
    const INPUT_TYPE: PyStaticExpr =
        type_hint_union!(IRI::INPUT_TYPE, <(String, bool)>::INPUT_TYPE);
    type Error = PyErr;

    fn extract(ob: Borrowed<'_, 'py, PyAny>) -> Result<Self, Self::Error> {
        if let Ok(a) = ob.cast::<IRI>() {
            return Ok(IRIParam::IRI(a.get().clone()));
        }

        if let Ok((str, is_absolute)) = ob.extract::<(String, bool)>() {
            if is_absolute {
                return Ok(IRIParam::StrIri(str));
            } else {
                let (prefix, reference) = if let Some((first, second)) = str.split_once(':') {
                    (Some(first.to_owned()), second.to_owned())
                } else {
                    (None, str.to_owned())
                };
                return Ok(IRIParam::Curie(prefix, reference));
            }
        }

        if let Ok(s) = ob.extract::<String>() {
            if s.contains("://") {
                // looks like an IRI
                return Ok(IRIParam::StrIri(s));
            } else if let Some((first, second)) = s.split_once(':') {
                // looks like a CURIE
                return Ok(IRIParam::Curie(Some(first.to_owned()), second.to_owned()));
            } else {
                return Ok(IRIParam::Curie(None, s.to_owned()));
            }
        }

        // Strings above retain ontology-specific CURIE handling; entities use
        // the same IRI conversion as model constructors.
        ob.extract::<IRI>().map(IRIParam::IRI)
    }
}

/// Ontology input for an annotation subject: an anonymous individual (or a
/// `_:` string).
#[derive(Debug, Clone)]
pub enum AnnotationSubjectParam {
    AnonymousIndividual(AnonymousIndividual),
    IRI(IRIParam),
}

impl AnnotationSubjectParam {
    pub fn into_subject(
        self,
        prefix_mapping: &curie::PrefixMapping,
        build: &Build<ArcStr>,
    ) -> PyResult<horned_owl::model::AnnotationSubject<ArcStr>> {
        match self {
            AnnotationSubjectParam::AnonymousIndividual(individual) => {
                Ok(AnnotationSubject::from(individual).into())
            }
            AnnotationSubjectParam::IRI(iri) => Ok(iri.into_iri(prefix_mapping, build)?.into()),
        }
    }
}

impl<'py> FromPyObject<'_, 'py> for AnnotationSubjectParam {
    const INPUT_TYPE: PyStaticExpr =
        type_hint_union!(AnnotationSubject::INPUT_TYPE, <(String, bool)>::INPUT_TYPE);
    type Error = PyErr;

    fn extract(ob: Borrowed<'_, 'py, PyAny>) -> Result<Self, Self::Error> {
        if let Ok(AnnotationSubject::AnonymousIndividual(individual)) =
            ob.extract::<AnnotationSubject>()
        {
            return Ok(AnnotationSubjectParam::AnonymousIndividual(individual));
        }
        ob.extract::<IRIParam>().map(AnnotationSubjectParam::IRI)
    }
}

#[pymodule(name = "model")]
pub mod py_model {
    #[pymodule_export]
    use super::{
        AnnotatedComponent, Annotation, AnnotationAssertion, AnnotationProperty,
        AnnotationPropertyDomain, AnnotationPropertyRange, AnonymousIndividual,
        AsymmetricObjectProperty, AtomBase, BuiltInAtom, Class, ClassAssertion, ClassAtom,
        ClassExpressionBase, ComponentBase, DataAllValuesFrom, DataComplementOf,
        DataExactCardinality, DataHasValue, DataIntersectionOf, DataMaxCardinality,
        DataMinCardinality, DataOneOf, DataProperty, DataPropertyAssertion, DataPropertyAtom,
        DataPropertyDomain, DataPropertyRange, DataRangeAtom, DataRangeBase, DataSomeValuesFrom,
        DataUnionOf, Datatype, DatatypeDefinition, DatatypeLiteral, DatatypeRestriction,
        DeclareAnnotationProperty, DeclareClass, DeclareDataProperty, DeclareDatatype,
        DeclareNamedIndividual, DeclareObjectProperty, DifferentIndividuals,
        DifferentIndividualsAtom, DisjointClasses, DisjointDataProperties,
        DisjointObjectProperties, DisjointUnion, DocIRI, EntityKind, EquivalentClasses,
        EquivalentDataProperties, EquivalentObjectProperties, Facet, FacetRestriction,
        FunctionalDataProperty, FunctionalObjectProperty, HasKey, Import, IndividualBase,
        InverseFunctionalObjectProperty, InverseObjectProperties, InverseObjectProperty,
        IrreflexiveObjectProperty, LanguageLiteral, LiteralBase, NamedIndividual,
        NegativeDataPropertyAssertion, NegativeObjectPropertyAssertion, ObjectAllValuesFrom,
        ObjectComplementOf, ObjectExactCardinality, ObjectHasSelf, ObjectHasValue,
        ObjectIntersectionOf, ObjectMaxCardinality, ObjectMinCardinality, ObjectOneOf,
        ObjectProperty, ObjectPropertyAssertion, ObjectPropertyAtom, ObjectPropertyDomain,
        ObjectPropertyExpressionBase, ObjectPropertyRange, ObjectSomeValuesFrom, ObjectUnionOf,
        OntologyAnnotation, OntologyID, ReflexiveObjectProperty, Rule, SameIndividual,
        SameIndividualAtom, SimpleLiteral, SubAnnotationPropertyOf, SubClassOf, SubDataPropertyOf,
        SubObjectPropertyOf, SymmetricObjectProperty, TransitiveObjectProperty, Variable, IRI,
    };
}
