//! Per-axiom rules of OWL 2 DL and of the EL, QL and RL profiles.

use std::fmt;

use owl_profile_validator::{
    Profile, check_annotation_anonymous_individuals, check_assertion_individuals,
    check_axiom_data_ranges, check_axiom_form, check_axiom_literal_datatypes,
    check_axiom_literal_lexical_forms, check_datatype_declaration,
    check_el_axiom_object_properties, check_el_chain_ranges, check_el_class_expressions,
    check_ontology_annotation_anonymous_individuals, check_ontology_annotation_literal_datatypes,
    check_ontology_annotation_literal_lexical_forms, check_ql_class_positions,
    check_reserved_entity, check_rl_class_positions, check_rl_predefined_properties,
    check_top_data_property_usage,
};
use owl_structural_model::Axiom;

use crate::ontology::ParsedOntology;
use crate::verdict::Verdict;

/// The local rules of one profile, or of OWL 2 DL alone.
pub(crate) struct ProfileRules {
    profile: Option<Profile>,
}

impl ProfileRules {
    pub(crate) const fn dl() -> Self {
        Self { profile: None }
    }

    pub(crate) const fn new(profile: Profile) -> Self {
        Self {
            profile: Some(profile),
        }
    }

    pub(crate) fn verdict(&self, ontology: &ParsedOntology) -> Verdict {
        let annotations = ontology.annotations();
        let header = match self.profile {
            None => match check_ontology_annotation_literal_lexical_forms(annotations) {
                Ok(None) => None,
                Ok(Some(violation)) => Some(excluded("ontology annotation literal", violation)),
                Err(undecided) => Some(Verdict::Undecided(format!("{undecided:?}"))),
            },
            Some(profile) => check_ontology_annotation_literal_datatypes(profile, annotations)
                .map(|violation| excluded("ontology annotation datatype", violation))
                .or_else(|| {
                    check_ontology_annotation_anonymous_individuals(profile, annotations)
                        .map(|violation| excluded("ontology annotation individual", violation))
                }),
        };
        if let Some(verdict) = header {
            return verdict;
        }
        if let Some(verdict) = ontology.axioms().iter().find_map(|axiom| self.axiom(axiom)) {
            return verdict;
        }
        if self.profile == Some(Profile::El) {
            let budget = 4096usize.saturating_mul(ontology.axioms().len().max(1));
            match check_el_chain_ranges(ontology.axioms(), budget) {
                Ok(None) => {}
                Ok(Some(violation)) => return excluded("EL chain ranges", violation),
                Err(limit) => return Verdict::Undecided(format!("EL chain ranges: {limit:?}")),
            }
        }
        Verdict::Member
    }

    fn axiom(&self, axiom: &Axiom) -> Option<Verdict> {
        let Some(profile) = self.profile else {
            return dl_axiom(axiom);
        };
        if let Some(violation) = check_axiom_form(profile, axiom) {
            return Some(excluded("axiom form", violation.condition));
        }
        let local = check_datatype_declaration(profile, axiom)
            .map(|violation| excluded("datatype declaration", violation))
            .or_else(|| check_axiom_data_ranges(profile, axiom).map(|v| excluded("data range", v)))
            .or_else(|| {
                check_axiom_literal_datatypes(profile, axiom)
                    .map(|v| excluded("literal datatype", v))
            })
            .or_else(|| {
                check_assertion_individuals(profile, axiom)
                    .map(|v| excluded("assertion individual", v))
            })
            .or_else(|| {
                check_annotation_anonymous_individuals(profile, axiom)
                    .map(|v| excluded("annotation individual", v))
            });
        local.or_else(|| match profile {
            Profile::El => check_el_class_expressions(axiom)
                .map(|v| excluded("EL class expression", v))
                .or_else(|| {
                    check_el_axiom_object_properties(axiom)
                        .map(|v| excluded("EL object property", v))
                }),
            Profile::Ql => {
                check_ql_class_positions(axiom).map(|v| excluded("QL class position", v))
            }
            Profile::Rl => check_rl_class_positions(axiom)
                .map(|v| excluded("RL class position", v))
                .or_else(|| {
                    check_rl_predefined_properties(axiom).map(|v| excluded("RL property", v))
                }),
        })
    }
}

fn dl_axiom(axiom: &Axiom) -> Option<Verdict> {
    if let Axiom::Declaration { entity, .. } = axiom
        && let Some(entity) = check_reserved_entity(entity)
    {
        return Some(excluded("reserved entity", entity));
    }
    if let Some(violation) = check_top_data_property_usage(axiom) {
        return Some(excluded("owl:topDataProperty", violation));
    }
    match check_axiom_literal_lexical_forms(axiom) {
        Ok(None) => None,
        Ok(Some(violation)) => Some(excluded("literal lexical form", violation)),
        Err(undecided) => Some(Verdict::Undecided(format!(
            "literal lexical form: {undecided:?}"
        ))),
    }
}

fn excluded(rule: &str, evidence: impl fmt::Debug) -> Verdict {
    Verdict::Excluded(format!("{rule}: {evidence:?}"))
}
