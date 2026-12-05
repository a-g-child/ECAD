//! Duplicate electrical occurrences once per source identity, then reconnect only the copies.
use super::*;

#[derive(Default)]
pub(super) struct CopiedElectrical {
    pub devices: BTreeMap<DeviceId, DeviceId>,
    pub terminals: BTreeMap<TerminalId, TerminalId>,
    pub wires: BTreeMap<ConductorId, ConductorId>,
    pub cables: BTreeMap<CableId, CableId>,
}

impl CopiedElectrical {
    pub fn build(
        clip: &SheetClipboard,
        dest: &Project,
        ids: IdSource<'_>,
        commands: &mut Vec<Command>,
    ) -> PasteResult<Self> {
        let p = &clip.source;
        let mut devices = BTreeSet::new();
        let mut wires = BTreeSet::new();
        let mut cables = BTreeSet::new();
        let mut routed_ends = BTreeMap::new();
        for t in &clip.objects {
            match *t {
                ObjectRef::Symbol(id) => {
                    let s = p.symbol_representation(id).unwrap();
                    devices.insert(s.device);
                    devices.extend(s.overview_device);
                }
                ObjectRef::Anchor(id) => {
                    devices.insert(
                        p.terminal_owner(p.drawing().terminal_anchor(id).unwrap().terminal)
                            .unwrap(),
                    );
                }
                ObjectRef::Route(id) => {
                    let route = p.drawing().route(id).unwrap();
                    wires.insert(route.conductor);
                    let ends = route.anchors.map(|anchor| {
                        anchor.and_then(|a| {
                            let owner = p
                                .symbol_anchor_owner(a)
                                .map_or(ObjectRef::Anchor(a), ObjectRef::Symbol);
                            clip.objects
                                .contains(&owner)
                                .then(|| p.drawing().terminal_anchor(a).unwrap().terminal)
                        })
                    });
                    routed_ends.insert(route.conductor, ends);
                }
                ObjectRef::Cable(id) => {
                    cables.insert(id);
                    let c = p.cable(id).unwrap();
                    wires.extend(c.conductors());
                    for end in [End::A, End::B] {
                        if let CableEndpoint::Device(d) = c.endpoint(end) {
                            devices.insert(d);
                        }
                    }
                    for bond in c.structure().bonds() {
                        devices.insert(p.terminal_owner(bond.terminal()).unwrap());
                    }
                }
                _ => {}
            }
        }
        let mut map = Self::default();
        let mut names = dest
            .devices()
            .map(|d| d.designation().to_owned())
            .chain(dest.cables().map(|c| c.designation().to_owned()))
            .collect();
        let mut numbers = dest.wire_numbers().map(|(_, n)| n.to_owned()).collect();
        let mut ordered = devices
            .into_iter()
            .map(|id| p.device(id).unwrap())
            .collect::<Vec<_>>();
        ordered.sort_by_key(|d| d.designation());
        for d in ordered {
            map.add_device(
                p,
                d,
                allocate_name(d.designation(), &mut names),
                ids,
                commands,
            )?;
        }
        for bridge in p.terminal_bridges() {
            if bridge.terminals().all(|t| map.terminals.contains_key(&t)) {
                commands.push(Command::InsertTerminalBridge(TerminalBridge::new(
                    TerminalBridgeId::new(ids()?)?,
                    bridge.subsystem(),
                    bridge.terminals().map(|t| map.terminals[&t]),
                )?));
            }
        }
        for old in wires {
            let w = p.conductor(old).unwrap();
            let id = ConductorId::new(ids()?)?;
            map.wires.insert(old, id);
            let source_ends = routed_ends
                .get(&old)
                .copied()
                .unwrap_or_else(|| [End::A, End::B].map(|end| w.endpoint(end)));
            let [a, b] = source_ends.map(|end| end.and_then(|t| map.terminals.get(&t).copied()));
            commands.push(Command::InsertConductor(
                Conductor::new(id, a, b).with_physical(w.physical().clone()),
            ));
            if let Some(n) = p.wire_number(old) {
                commands.push(Command::ReplaceWireNumbers(
                    [(id, Some(allocate_name(n, &mut numbers)))].into(),
                ));
            }
        }
        for old in cables {
            let c = p.cable(old).unwrap();
            let id = CableId::new(ids()?)?;
            map.cables.insert(old, id);
            let [a, b] = [End::A, End::B].map(|end| match c.endpoint(end) {
                CableEndpoint::Device(d) => CableEndpoint::Device(map.devices[&d]),
                other => other,
            });
            let copied = Cable::new(
                id,
                allocate_name(c.designation(), &mut names),
                a,
                b,
                c.conductors().map(|w| map.wires[&w]),
            )?
            .with_class(c.class().to_owned())?
            .with_connectors([End::A, End::B].map(|end| {
                c.connector(end).map(|r| ConnectorRef {
                    device: map.devices[&r.device],
                    ..r
                })
            }))
            .with_structure(
                c.structure()
                    .remap(|w| map.wires[&w], |t| map.terminals[&t])?,
            )?;
            commands.push(Command::InsertCable(copied));
            if let Some(mut state) = p.cable_part_state(old).cloned() {
                state.requirements = state
                    .requirements
                    .into_iter()
                    .map(|(w, r)| (map.wires[&w], r))
                    .collect();
                if let Some(a) = &mut state.assignment {
                    commands.push(Command::InsertCablePart(
                        p.cable_part(a.part).expect("bundled part").clone(),
                    ));
                    for w in a.cores.values_mut() {
                        *w = map.wires[w];
                    }
                }
                commands.push(Command::CablePartState { cable: id, state });
            }
        }
        Ok(map)
    }

    fn add_device(
        &mut self,
        p: &Project,
        d: &Device,
        name: String,
        ids: IdSource<'_>,
        commands: &mut Vec<Command>,
    ) -> PasteResult<()> {
        let id = DeviceId::new(ids()?)?;
        self.devices.insert(d.id(), id);
        let mut terminals = Vec::new();
        for t in d.terminals() {
            let new = TerminalId::new(ids()?)?;
            self.terminals.insert(t.id(), new);
            terminals.push(Terminal::new(new, t.number())?);
        }
        let t = &self.terminals;
        let mut device = Device::new(id, name, terminals)?
            .with_kind(d.kind())
            .with_connectors(
                d.connectors()
                    .cloned()
                    .map(|mut c| {
                        c.contacts = c.contacts.into_iter().map(|(k, v)| (t[&k], v)).collect();
                        c.unused = c.unused.into_iter().map(|k| t[&k]).collect();
                        c
                    })
                    .collect(),
            )?
            .with_internal_links(
                d.internal_links()
                    .map(|l| InternalLink::new(l.id(), l.terminals().map(|k| t[&k])))
                    .collect::<Result<Vec<_>, _>>()?,
            )?;
        if let Some(s) = d.subsystem() {
            device = device.in_subsystem(s);
        }
        for part in d.connectors().filter_map(|c| c.part) {
            commands.push(Command::InsertManufacturerPart(
                p.manufacturer_part(part)
                    .ok_or(PartError::Missing(part))?
                    .clone(),
            ));
        }
        commands.push(Command::InsertDevice(device));
        if let Some(mut state) = p.device_part_state(d.id()).cloned() {
            state.requirements.terminals = state
                .requirements
                .terminals
                .into_iter()
                .map(|(k, v)| (t[&k], v))
                .collect();
            if let Some(a) = &mut state.assignment {
                commands.push(Command::InsertManufacturerPart(
                    p.manufacturer_part(a.part).expect("bundled part").clone(),
                ));
                for v in a.terminals.values_mut().flatten() {
                    *v = t[v];
                }
            }
            let mut mapping = p.part_reference_mapping(d.id()).cloned();
            if let Some(m) = &mut mapping {
                commands.push(
                    SymbolCommand::InsertRevision(
                        p.symbol_revision(m.mapping.symbol)
                            .expect("bundled revision")
                            .clone()
                            .into(),
                    )
                    .into(),
                );
                for b in m.connections.values_mut() {
                    b.terminal = b.terminal.map(|k| t[&k]);
                }
            }
            commands.push(Command::DevicePartChoice {
                device: id,
                state,
                mapping,
            });
        }
        Ok(())
    }
}
