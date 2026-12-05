//! Retained saved choices; reading never opens a draft or changes publication observations.
use crate::{
    controller::DesktopBridge,
    dto::*,
    project_templates::{TemplateCatalog, name_families, saved_row},
};
use ecad_adapters::TemplateLibraryFile;
use ecad_app::{Revision, VersionedTemplateLibraryStore};
use ecad_domain::*;
use std::{collections::BTreeMap, sync::Arc};

pub(crate) struct CapturedTemplates {
    token: String,
    revision: Revision,
    bodies: BTreeMap<TemplateRevisionRef, Arc<TemplateRevision>>,
}
impl DesktopBridge {
    pub(crate) fn saved_template_catalog(&mut self) -> Result<TemplateCatalog, BridgeError> {
        let project = self.document.session().project();
        let mut bodies: BTreeMap<_, _> = project
            .template_revisions()
            .map(|body| (body.reference(), Arc::new(body.clone())))
            .collect();
        let mut sources: BTreeMap<_, _> = bodies.keys().map(|pin| (*pin, "Project")).collect();
        let mut numbers = BTreeMap::new();
        let mut library_error = None;
        if let Some(path) = &self.templates.path {
            match TemplateLibraryFile::new(path).load_snapshot() {
                Ok(snapshot) => {
                    if snapshot.catalog.revisions().any(|body| {
                        bodies
                            .get(&body.reference())
                            .is_some_and(|old| old.as_ref() != body)
                    }) {
                        library_error = Some("Local library contains a conflicting immutable revision. Showing project copies only.".into());
                    } else {
                        let mut counts = BTreeMap::new();
                        for pin in snapshot.catalog.publication_order() {
                            let count = counts.entry(pin.definition).or_insert(0usize);
                            *count += 1;
                            numbers.insert(*pin, count.to_string());
                        }
                        for body in snapshot.catalog.revisions() {
                            let pin = body.reference();
                            sources.insert(
                                pin,
                                if bodies.contains_key(&pin) {
                                    "Project and library"
                                } else {
                                    "Library"
                                },
                            );
                            bodies.insert(pin, Arc::new(body.clone()));
                        }
                    }
                }
                Err(error) => {
                    library_error = Some(format!(
                        "Local library unavailable: {error}. Project copies remain available."
                    ))
                }
            }
        }
        let token = ecad_adapters::RandomIds::sheet()
            .map_err(|e| BridgeError::new("identity", e))?
            .to_string();
        let mut catalog = TemplateCatalog::new(project);
        catalog.saved = bodies
            .values()
            .flat_map(|body| body.variants())
            .map(|v| {
                let source = sources[&v.reference().revision_ref()];
                let label = if source == "Library" {
                    format!("{} · Library · {}", v.name(), v.reference().revision)
                } else {
                    v.name().to_owned()
                };
                let mut row = saved_row(v, label);
                row.source = source.into();
                row.publication_number = numbers.get(&v.reference().revision_ref()).cloned();
                row.preview = Some(v.into());
                row
            })
            .collect();
        name_families(&mut catalog.saved);
        // Identity breaks ties deterministically; it never implies publication order.
        catalog.saved.sort_by(|a, b| {
            a.label
                .to_lowercase()
                .cmp(&b.label.to_lowercase())
                .then(a.key.cmp(&b.key))
        });
        catalog.choices = catalog
            .saved
            .iter()
            .filter(|v| v.new_assignments)
            .map(|v| (v.key.clone(), v.label.clone()))
            .collect();
        catalog.token = Some(token.clone());
        catalog.library_error = library_error;
        self.template_choices = Some(CapturedTemplates {
            token,
            revision: self.document.session().revision(),
            bodies,
        });
        Ok(catalog)
    }
    pub(crate) fn validate_template_catalog(&self, token: Option<&str>) -> Result<(), BridgeError> {
        if let Some(token) = token {
            let current = self.template_choices.as_ref().is_some_and(|c| {
                c.token == token && c.revision == self.document.session().revision()
            });
            if !current {
                return Err(BridgeError::new(
                    "stale",
                    "Saved template choices changed. Reopen the chooser before applying.",
                ));
            }
        }
        Ok(())
    }
    pub(crate) fn saved_template_body(
        &self,
        token: Option<&str>,
        pin: TemplateVariantRef,
    ) -> Result<Arc<TemplateRevision>, BridgeError> {
        self.validate_template_catalog(token)?;
        let project = self.document.session().project();
        let body = if token.is_none() {
            project
                .template_revision(pin.revision_ref())
                .map(|r| Arc::new(r.clone()))
        } else {
            None
        };
        let body = body
            .or_else(|| {
                self.template_choices
                    .as_ref()
                    .filter(|c| c.revision == self.document.session().revision())
                    .and_then(|c| c.bodies.get(&pin.revision_ref()))
                    .cloned()
            })
            .ok_or_else(|| {
                BridgeError::new(
                    "template",
                    "This exact saved template is unavailable. Reopen the chooser.",
                )
            })?;
        if body.variant(pin.variant).is_none() {
            return Err(BridgeError::new(
                "template",
                "Saved paper variant is unavailable",
            ));
        }
        Ok(body)
    }
    pub(crate) fn saved_template_defaults(
        &self,
        token: Option<&str>,
        values: serde_json::Value,
    ) -> Result<(DrawingTemplateDefaults, Vec<Arc<TemplateRevision>>), BridgeError> {
        self.validate_template_catalog(token)?;
        let keys: BTreeMap<String, String> =
            serde_json::from_value(values.clone()).map_err(|e| BridgeError::new("template", e))?;
        let mut imports = BTreeMap::new();
        let mut candidate = self.document.session().project().clone();
        for key in keys.values() {
            let Some(SheetTemplate::Saved(pin)) = SheetTemplate::from_key(key) else {
                return Err(BridgeError::new(
                    "template",
                    "Select a saved template variant",
                ));
            };
            let body = self.saved_template_body(token, pin)?;
            candidate
                .insert_template_revision(body.clone())
                .map_err(|e| BridgeError::new("template", e))?;
            imports.insert(body.reference(), body);
        }
        let defaults = crate::project_templates::parse(&candidate, values)?;
        Ok((defaults, imports.into_values().collect()))
    }
}
