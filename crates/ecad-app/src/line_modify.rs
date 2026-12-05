//! Revision-bound edits to straight sheet artwork. All output uses integer micrometres.
use crate::{Command, DrawingCommand, Revision, Session};
use ecad_domain::{DrawingPoint, DrawingPolyline, PolylineId, ViewId};

/// Modification of one straight line or a picked pair.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LineOperation {
    /// Remove the picked portion up to a crossing.
    Trim,
    /// Lengthen one endpoint to a finite boundary.
    Extend,
    /// Join two retained sides with a bevel.
    Chamfer,
    /// Join two retained sides with a tangent circular arc.
    Fillet,
    /// Copy the line parallel to itself on the picked side.
    Offset,
}
impl LineOperation {
    /// Stable registry key, also returned when starting the canvas interaction.
    pub fn action(self) -> &'static str {
        match self {
            Self::Trim => "drawing.line.trim",
            Self::Extend => "drawing.line.extend",
            Self::Chamfer => "drawing.line.chamfer",
            Self::Fillet => "drawing.line.fillet",
            Self::Offset => "drawing.line.offset",
        }
    }
}

/// Validated exact replacements and insertions to be applied together at their original revision.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct LineModification {
    pub(crate) operation: LineOperation,
    pub(crate) revision: Revision,
    pub(crate) view: ViewId,
    replacements: Vec<DrawingPolyline>,
    addition: Option<DrawingPolyline>,
}

#[derive(Clone, Copy)]
struct Vector(f64, f64);
impl Vector {
    fn from(p: DrawingPoint) -> Result<Self, &'static str> {
        // Keep sub-micrometre precision during intersections and tangent construction.
        if p.x.unsigned_abs().max(p.y.unsigned_abs()) > 1 << 46 {
            return Err("Line coordinates exceed the supported construction range.");
        }
        Ok(Self(p.x as f64, p.y as f64))
    }
    fn point(self) -> Result<DrawingPoint, &'static str> {
        if !self.0.is_finite()
            || !self.1.is_finite()
            || self.0.abs().max(self.1.abs()) > (1u64 << 46) as f64
        {
            return Err("The constructed point is outside the drawing range.");
        }
        Ok(DrawingPoint {
            x: self.0.round() as i64,
            y: self.1.round() as i64,
        })
    }
    fn plus(self, b: Self) -> Self {
        Self(self.0 + b.0, self.1 + b.1)
    }
    fn minus(self, b: Self) -> Self {
        Self(self.0 - b.0, self.1 - b.1)
    }
    fn scale(self, k: f64) -> Self {
        Self(self.0 * k, self.1 * k)
    }
    fn dot(self, b: Self) -> f64 {
        self.0 * b.0 + self.1 * b.1
    }
    fn cross(self, b: Self) -> f64 {
        self.0 * b.1 - self.1 * b.0
    }
    fn length(self) -> f64 {
        self.0.hypot(self.1)
    }
    fn normal(self) -> Self {
        Self(-self.1, self.0)
    }
}

struct Line {
    shape: DrawingPolyline,
    a: Vector,
    dir: Vector,
    length: f64,
}
impl Line {
    fn read(s: &Session, view: ViewId, id: PolylineId) -> Result<Self, &'static str> {
        let p = s
            .project()
            .drawing()
            .polyline(id)
            .filter(|p| p.view == view && !p.ellipse && p.points.len() == 2)
            .ok_or("Pick a straight graphical line in this view.")?;
        let a = Vector::from(p.points[0])?;
        let delta = Vector::from(p.points[1])?.minus(a);
        let length = delta.length();
        if length == 0.0 {
            return Err("Pick a line with distinct endpoints.");
        }
        Ok(Self {
            shape: p.clone(),
            a,
            dir: delta.scale(1.0 / length),
            length,
        })
    }
    fn side(&self, pick: Vector, crossing: Vector) -> Result<usize, &'static str> {
        let side = pick.minus(crossing).dot(self.dir);
        if side.abs() < 0.5 {
            return Err("Pick a side away from the intersection.");
        }
        Ok(usize::from(side > 0.0))
    }
    fn replace(mut self, index: usize, end: Vector) -> Result<DrawingPolyline, &'static str> {
        let point = end.point()?;
        if point == self.shape.points[1 - index] {
            return Err("The edit would collapse this line.");
        }
        if point == self.shape.points[index] {
            return Err("This endpoint already meets the boundary.");
        }
        self.shape.points[index] = point;
        Ok(self.shape)
    }
}
impl LineModification {
    /// Construct the closed preview. The second pick is a boundary or retained line side,
    /// or a free point for offset. Fresh identity is used only for new artwork.
    pub fn build(
        s: &Session,
        view: ViewId,
        operation: LineOperation,
        first: (PolylineId, DrawingPoint),
        second: (Option<PolylineId>, DrawingPoint),
        distance: u32,
        fresh: PolylineId,
    ) -> Result<Self, &'static str> {
        let line = Line::read(s, view, first.0)?;
        let p = Vector::from(first.1)?;
        let q = Vector::from(second.1)?;
        let mut plan = Self {
            operation,
            revision: s.revision(),
            view,
            replacements: vec![],
            addition: None,
        };
        let size = f64::from(distance);
        if !matches!(operation, LineOperation::Trim | LineOperation::Extend) && size == 0.0 {
            return Err("Enter a positive dimension.");
        }
        let mut new = line.shape.clone();
        new.id = fresh;
        if operation == LineOperation::Offset {
            let side = line.dir.cross(q.minus(line.a));
            if side.abs() < 0.5 {
                return Err("Pick a side of the line for the offset.");
            }
            let shift = line.dir.normal().scale(size * side.signum());
            for pt in &mut new.points {
                *pt = Vector::from(*pt)?.plus(shift).point()?;
            }
            plan.addition = Some(new);
            return Ok(plan);
        }
        let other_id = second
            .0
            .filter(|id| *id != first.0)
            .ok_or("Pick a different straight line.")?;
        let other = Line::read(s, view, other_id)?;
        let det = line.dir.cross(other.dir);
        if det.abs() < 1e-10 {
            return Err("Choose two non-parallel lines.");
        }
        let delta = other.a.minus(line.a);
        let t = delta.cross(other.dir) / det;
        let u = delta.cross(line.dir) / det;
        let crossing = line.a.plus(line.dir.scale(t));
        if matches!(operation, LineOperation::Trim | LineOperation::Extend) {
            if u < -0.001 || u > other.length + 0.001 {
                return Err("The boundary segment does not reach the intersection.");
            }
            let index = if operation == LineOperation::Trim {
                if t <= 0.0 || t >= line.length {
                    return Err("Choose a boundary crossing the interior of the line.");
                }
                line.side(p, crossing)?
            } else {
                if (0.0..=line.length).contains(&t) {
                    return Err("The boundary must be beyond an endpoint.");
                }
                usize::from(t > line.length)
            };
            plan.replacements.push(line.replace(index, crossing)?);
            return Ok(plan);
        }
        let retained = line.side(p, crossing)?;
        let retained_other = other.side(q, crossing)?;
        let ray = |l: &Line, index| l.dir.scale(if index == 1 { 1.0 } else { -1.0 });
        let a = ray(&line, retained);
        let b = ray(&other, retained_other);
        let theta = a.cross(b).abs().atan2(a.dot(b));
        let setback = if operation == LineOperation::Fillet {
            size / (theta / 2.0).tan()
        } else {
            size
        };
        if setback >= (if retained == 1 { line.length - t } else { t })
            || setback
                >= (if retained_other == 1 {
                    other.length - u
                } else {
                    u
                })
        {
            return Err("Reduce the dimension to fit the retained sides.");
        }
        let start = crossing.plus(a.scale(setback));
        let end = crossing.plus(b.scale(setback));
        new.points = vec![start.point()?];
        if operation == LineOperation::Fillet {
            let center = start.plus(a.normal().scale(size * a.cross(b).signum()));
            let radial = start.minus(center);
            let sweep = -(std::f64::consts::PI - theta) * a.cross(b).signum();
            let (sin, cos) = (sweep / 2.0).sin_cos();
            new.points.push(
                center
                    .plus(radial.scale(cos))
                    .plus(radial.normal().scale(sin))
                    .point()?,
            );
            new.arc = true;
        }
        new.points.push(end.point()?);
        new.points.dedup();
        if new.points.len() < 2 || (new.arc && !DrawingPolyline::valid_arc(&new.points)) {
            return Err("The corner is too small at drawing precision.");
        }
        for (l, index, point) in [
            (line, 1 - retained, start),
            (other, 1 - retained_other, end),
        ] {
            if l.shape.points[index] != point.point()? {
                plan.replacements.push(l.replace(index, point)?);
            }
        }
        plan.addition = Some(new);
        Ok(plan)
    }
    /// Result geometry for the transient canvas preview.
    pub fn paths(&self) -> impl Iterator<Item = &DrawingPolyline> {
        self.replacements.iter().chain(self.addition.iter())
    }
    pub(crate) fn commands(self) -> Vec<Command> {
        self.replacements
            .into_iter()
            .map(DrawingCommand::ReplacePolyline)
            .chain(self.addition.map(DrawingCommand::InsertPolyline))
            .map(Command::Drawing)
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use ecad_domain::{DrawingView, Project, ProjectId};
    fn pt(x: i64, y: i64) -> DrawingPoint {
        DrawingPoint { x, y }
    }
    #[test]
    fn invalid_sides_boundaries_and_dimensions_never_create_a_proposal() {
        let view = ViewId::new(1).unwrap();
        let mut project = Project::new(ProjectId::new(1).unwrap());
        project
            .insert_drawing_view(DrawingView {
                id: view,
                name: "Test".into(),
                overrides: Default::default(),
            })
            .unwrap();
        let id = |n| PolylineId::new(n).unwrap();
        for (n, p) in [
            (1, [pt(0, 0), pt(10000, 0)]),
            (2, [pt(5000, -5000), pt(5000, 5000)]),
            (3, [pt(0, 2000), pt(10000, 2000)]),
            (4, [pt(5000, 8000), pt(5000, 9000)]),
        ] {
            project
                .insert_drawing_polyline(DrawingPolyline {
                    arc: false,
                    id: id(n),
                    view,
                    points: p.to_vec(),
                    ellipse: false,
                    corner_radii: [0; 4],
                    appearance: Default::default(),
                })
                .unwrap();
        }
        let s = Session::new(project);
        let preview = |op, b, p, d| {
            LineModification::build(
                &s,
                view,
                op,
                (id(1), pt(1000, 0)),
                (Some(id(b)), p),
                d,
                id(10),
            )
        };
        assert!(preview(LineOperation::Fillet, 2, pt(5000, 4000), 6000).is_err());
        assert!(preview(LineOperation::Chamfer, 2, pt(5000, 0), 1000).is_err());
        assert!(preview(LineOperation::Extend, 2, pt(5000, 0), 0).is_err());
        assert!(preview(LineOperation::Trim, 3, pt(5000, 2000), 0).is_err());
        assert!(preview(LineOperation::Trim, 4, pt(5000, 8000), 0).is_err());
        assert!(preview(LineOperation::Offset, 1, pt(1000, 0), 1000).is_err());
        assert!(preview(LineOperation::Offset, 1, pt(1000, 1000), 0).is_err());
        let fillet = preview(LineOperation::Fillet, 2, pt(5000, 4000), 2000).unwrap();
        let arc = &fillet.addition.unwrap().points;
        for p in arc {
            let radius = ((p.x - 3000) as f64).hypot((p.y - 2000) as f64);
            assert!((radius - 2000.0).abs() < 1.0);
        }
        assert_eq!(s.undo_len(), 0);
    }
}
