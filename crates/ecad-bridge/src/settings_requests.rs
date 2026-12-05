//! Settings transport orchestration; retained profile state is separate from document history.
use super::*;
impl DesktopBridge {
    pub(super) fn settings_request(&mut self, request: Request) -> Result<Response, BridgeError> {
        match request {
            Request::LoadUserDefaults {} => {
                let settings = crate::user_defaults::load(self.user_defaults_path.as_deref())?;
                Ok(Response {
                    defaults: Some(defaults::project(&settings)),
                    ..Response::default()
                })
            }
            Request::SaveUserDefaults {
                defaults, expected, ..
            } => {
                crate::user_defaults::save(self.user_defaults_path.as_deref(), defaults, expected)?;
                Ok(Response::default())
            }
            Request::PlaceNamedLabel {
                context,
                name,
                attachment,
                input,
            } => self.place_named_label(context, name, attachment, input),
            Request::EditGlobalLabel {
                context,
                id,
                net,
                name,
                attachment,
                input,
            } => self.edit_global_label(context, id, net, name, attachment, input),
            Request::EditNamedNet {
                context,
                id,
                name,
                input,
            } => {
                let context = self.context(context)?;
                let nets = self.document.session().project().named_nets();
                let id = match id {
                    Some(raw) => {
                        let id = raw.parse().map_err(|e| BridgeError::new("net", e))?;
                        if !nets.contains_key(&id) {
                            return Err(BridgeError::new("net", "Choose an existing net"));
                        }
                        id
                    }
                    None if name.is_some() => {
                        let id = ecad_adapters::RandomIds::net()
                            .map_err(|e| BridgeError::new("identity", e))?;
                        if nets.contains_key(&id) {
                            return Err(BridgeError::new(
                                "identity",
                                "Net identity already in use",
                            ));
                        }
                        id
                    }
                    None => return Err(BridgeError::new("net", "Choose a net to remove")),
                };
                self.invoke(ActionInvocation {
                    input_id: input_id(&input)?,
                    action: ActionId::new("project.nets.edit").expect("builtin"),
                    source: InvocationSource::Toolbar,
                    repeat: false,
                    context,
                    parameters: ActionParameters::NamedNet(id, name),
                })
            }
            Request::UpdateMetadata {
                template_catalog,
                template_defaults,
                context,
                values,
                input,
            } => {
                let context = self.context(context)?;
                let values = metadata::parse(values)?;
                let properties = template_defaults.is_some();
                let parameters = if let Some(defaults) = template_defaults {
                    let (templates, imports) =
                        self.saved_template_defaults(template_catalog.as_deref(), defaults)?;
                    ActionParameters::ProjectProperties {
                        metadata: values,
                        templates,
                        imports,
                    }
                } else {
                    ActionParameters::ProjectMetadata(values)
                };
                let revision = self.document.session().revision();
                let invocation = ActionInvocation {
                    input_id: input_id(&input)?,
                    action: ActionId::new("document.metadata.edit").expect("builtin"),
                    source: InvocationSource::Toolbar,
                    repeat: false,
                    context,
                    parameters,
                };
                let mut response = self.invoke(invocation)?;
                response.message = Some(
                    if self.document.session().revision() == revision {
                        if properties {
                            "Project properties already match · no document changes"
                        } else {
                            "Project information already matches · no document changes"
                        }
                    } else {
                        if properties {
                            "Project properties updated · one undo operation"
                        } else {
                            "Project information updated · one undo operation"
                        }
                    }
                    .into(),
                );
                Ok(response)
            }
            Request::UpdateDefaults {
                context,
                defaults,
                input,
            } => {
                let context = self.context(context)?;
                let settings = defaults::replace(
                    self.document.session().project().drawing().settings(),
                    defaults,
                )?;
                let revision = self.document.session().revision();
                let invocation = ActionInvocation {
                    input_id: input_id(&input)?,
                    action: ActionId::new("drawing.styles.edit").expect("builtin"),
                    source: InvocationSource::Toolbar,
                    repeat: false,
                    context,
                    parameters: ActionParameters::DrawingSettings(settings),
                };
                let mut response = self.invoke(invocation)?;
                response.message = Some(
                    if self.document.session().revision() == revision {
                        "Drawing defaults already match · no document changes"
                    } else {
                        "Drawing defaults updated · one undo operation"
                    }
                    .into(),
                );
                Ok(response)
            }
            Request::CancelProfileImport {} => {
                self.profiles.invalidate();
                Ok(Response::default())
            }
            Request::LoadProfiles {} => self.profiles.load(),
            Request::SaveProfile {
                token,
                id,
                name,
                values,
                ..
            } => self.profiles.save(&token, id, name, values),
            Request::PreviewProfileImport {
                context,
                token,
                id,
                fields,
            } => {
                self.profiles.invalidate();
                self.context(context)?;
                self.profiles
                    .prepare(self.document.session(), &token, &id, fields)
            }
            Request::CommitProfileImport { token, input } => {
                let preview = self.profiles.take(&token)?;
                let mut context = ActionContext::for_session(self.document.session());
                context.revision = Some(preview.revision());
                let revision = self.document.session().revision();
                let invocation = ActionInvocation {
                    input_id: input_id(&input)?,
                    action: ActionId::new("document.metadata.edit").expect("builtin"),
                    source: InvocationSource::Toolbar,
                    repeat: false,
                    context,
                    parameters: ActionParameters::ProfileImport(preview),
                };
                let mut response = self.invoke(invocation)?;
                response.message = Some(
                    if revision == self.document.session().revision() {
                        "Profile values already match · no document changes"
                    } else {
                        "Profile values imported · one undo operation"
                    }
                    .into(),
                );
                Ok(response)
            }
            _ => unreachable!("settings routing"),
        }
    }
}
