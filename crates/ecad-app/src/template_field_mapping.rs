//! Closed value mappings copy semantic identities and retain every unmatched sheet-owned value.
use crate::TemplateAdoptionError;
use ecad_domain::*;
use std::collections::BTreeSet;
/// An explicit target value or copy from a source semantic field; never a cell position.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TemplateFieldValueMapping {
    /// Target field in the chosen variant's schema.
    pub field: TemplateFieldId,
    /// Source field in the same definition. Its explicit value or original default is copied.
    pub source: Option<TemplateFieldId>,
    /// Exact literal override. Neither source nor value explicitly restores the target default.
    pub value: Option<String>,
}
pub(crate) fn map_values(
    project: &Project,
    old: &DrawingSheet,
    source: TemplateVariantRef,
    target: &SavedTemplateVariant,
    mappings: &[TemplateFieldValueMapping],
    row: &mut SheetTemplateAssignment,
) -> Result<(), TemplateAdoptionError> {
    let source_layout = project
        .saved_template(source)
        .map_err(ModelError::from)?
        .layout();
    let mut seen = BTreeSet::new();
    for mapping in mappings {
        if !seen.insert(mapping.field) || (mapping.source.is_some() && mapping.value.is_some()) {
            return Err(TemplateAdoptionError::Mapping);
        }
        let field = target
            .layout()
            .fields()
            .iter()
            .find(|f| f.id == mapping.field)
            .ok_or(TemplateAdoptionError::Mapping)?;
        if mapping.source.is_none() && mapping.value.is_none() {
            row.entries.remove(&SheetFieldRef {
                definition: source.definition,
                field: field.id,
            });
            continue;
        }
        let value = if let Some(value) = &mapping.value {
            value.clone()
        } else {
            let id = mapping.source.expect("exclusive source");
            old.entries
                .get(&SheetFieldRef {
                    definition: source.definition,
                    field: id,
                })
                .cloned()
                .or_else(|| {
                    source_layout
                        .fields()
                        .iter()
                        .find(|f| f.id == id)
                        .and_then(|f| f.default.clone())
                })
                .ok_or(TemplateAdoptionError::Mapping)?
        };
        field
            .validate_value(&value)
            .map_err(|e| TemplateAdoptionError::Model(SheetError::Fields(e).into()))?;
        row.entries.insert(
            SheetFieldRef {
                definition: source.definition,
                field: field.id,
            },
            value,
        );
    }
    for field in target.layout().fields() {
        let value = row
            .entries
            .get(&SheetFieldRef {
                definition: source.definition,
                field: field.id,
            })
            .map(String::as_str)
            .or(field.default.as_deref());
        if let Some(value) = value {
            field
                .validate_value(value)
                .map_err(|e| TemplateAdoptionError::Model(SheetError::Fields(e).into()))?;
        }
        if field.required && value.is_none_or(|v| v.trim().is_empty()) {
            return Err(TemplateAdoptionError::Required {
                sheet: old.id,
                field: field.id,
            });
        }
    }
    Ok(())
}
