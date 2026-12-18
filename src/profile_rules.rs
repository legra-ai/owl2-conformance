//! Per-axiom rules of OWL 2 DL and of the EL, QL and RL profiles.

use std::fmt;

use owl_profile_validator::{
    ElChainRanges, Profile, check_annotation_anonymous_individuals, check_assertion_individuals,
    check_axiom_data_ranges, check_axiom_form, check_axiom_literal_datatypes,
    check_axiom_literal_lexical_forms, check_datatype_declaration,
    check_el_axiom_object_properties, check_el_class_expressions,
    check_ontology_annotation_anonymous_individuals, check_ontology_annotation_literal_datatypes,
    check_ontology_annotation_literal_lexical_forms, check_ql_class_positions,
    check_reserved_entity, check_rl_class_positions, check_rl_predefined_properties,
    check_top_data_property_usage,
};
use owl_structural_model::Axiom;

use crate::ontology::ParsedOntology;
use crate::verdict::{Verdict, closure};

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

    pub(crate) async fn verdict(&self, ontology: &ParsedOntology) -> Verdict {
        if let Some(verdict) = self.header(ontology).await {
            return verdict;
        }
        for axiom in ontology.axioms() {
            if let Some(verdict) = self.axiom(axiom).await {
                return verdict;
            }
        }
        if self.profile == Some(Profile::El) {
            let budget = 4096usize.saturating_mul(ontology.axioms().len().max(1));
            return closure(
                ElChainRanges::new(budget),
                ontology.axioms(),
                "EL chain ranges",
            )
            .await;
        }
        Verdict::Member
    }

    async fn header(&self, ontology: &ParsedOntology) -> Option<Verdict> {
        let annotations = ontology.annotations();
        let Some(profile) = self.profile else {
            return match check_ontology_annotation_literal_lexical_forms(annotations).await {
                Ok(None) => None,
                Ok(Some(violation)) => Some(excluded("ontology annotation literal", violation)),
                Err(undecided) => Some(Verdict::Undecided(format!("{undecided:?}"))),
            };
        };
        if let Some(violation) =
            check_ontology_annotation_literal_datatypes(profile, annotations).await
        {
            return Some(excluded("ontology annotation datatype", violation));
        }
        check_ontology_annotation_anonymous_individuals(profile, annotations)
            .await
            .map(|violation| excluded("ontology annotation individual", violation))
    }

    async fn axiom(&self, axiom: &Axiom) -> Option<Verdict> {
        let Some(profile) = self.profile else {
            return dl_axiom(axiom).await;
        };
        if let Some(violation) = check_axiom_form(profile, axiom).await {
            return Some(excluded("axiom form", violation.condition));
        }
        if let Some(v) = check_datatype_declaration(profile, axiom).await {
            return Some(excluded("datatype declaration", v));
        }
        if let Some(v) = check_axiom_data_ranges(profile, axiom).await {
            return Some(excluded("data range", v));
        }
        if let Some(v) = check_axiom_literal_datatypes(profile, axiom).await {
            return Some(excluded("literal datatype", v));
        }
        if let Some(v) = check_assertion_individuals(profile, axiom).await {
            return Some(excluded("assertion individual", v));
        }
        if let Some(v) = check_annotation_anonymous_individuals(profile, axiom).await {
            return Some(excluded("annotation individual", v));
        }
        match profile {
            Profile::El => {
                if let Some(v) = check_el_class_expressions(axiom).await {
                    return Some(excluded("EL class expression", v));
                }
                check_el_axiom_object_properties(axiom)
                    .await
                    .map(|v| excluded("EL object property", v))
            }
            Profile::Ql => check_ql_class_positions(axiom)
                .await
                .map(|v| excluded("QL class position", v)),
            Profile::Rl => {
                if let Some(v) = check_rl_class_positions(axiom).await {
                    return Some(excluded("RL class position", v));
                }
                check_rl_predefined_properties(axiom)
                    .await
                    .map(|v| excluded("RL property", v))
            }
        }
    }
}

async fn dl_axiom(axiom: &Axiom) -> Option<Verdict> {
    if let Axiom::Declaration { entity, .. } = axiom
        && let Some(entity) = check_reserved_entity(entity).await
    {
        return Some(excluded("reserved entity", entity));
    }
    if let Some(violation) = check_top_data_property_usage(axiom).await {
        return Some(excluded("owl:topDataProperty", violation));
    }
    match check_axiom_literal_lexical_forms(axiom).await {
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
