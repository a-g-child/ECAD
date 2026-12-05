//! Checked two-point and multi-vertex artwork placement; source vertices and variable runs survive translation.
use crate::{
    DrawingPoint, FrameRect, SheetPaper, TemplateError, TemplateGraphic, TemplateGraphicId,
    TemplateGraphicShape, TemplatePrimitive, TemplateTextRun,
};
impl TemplateGraphic {
    /// Build one ordered paper path, retaining closing and nonconsecutive repeated vertices.
    /// Bounds and local vertices are exact integer micrometres; appearance uses creation defaults.
    /// # Errors
    /// Rejects fewer than two or more than 4096 points, consecutive duplicates, negative,
    /// overflowing or out-of-paper coordinates. No electrical connection is created.
    pub fn from_vertices(
        id: TemplateGraphicId,
        points: &[[i64; 2]],
        paper: &SheetPaper,
    ) -> Result<Self, TemplateError> {
        if !(2..=4096).contains(&points.len()) {
            return Err(TemplateError::Graphic);
        }
        let points = points
            .iter()
            .map(|p| {
                Ok([
                    u32::try_from(p[0]).map_err(|_| TemplateError::Graphic)?,
                    u32::try_from(p[1]).map_err(|_| TemplateError::Graphic)?,
                ])
            })
            .collect::<Result<Vec<_>, TemplateError>>()?;
        let x = points.iter().map(|p| p[0]).min().expect("nonempty path");
        let y = points.iter().map(|p| p[1]).min().expect("nonempty path");
        let right = points.iter().map(|p| p[0]).max().expect("nonempty path");
        let bottom = points.iter().map(|p| p[1]).max().expect("nonempty path");
        let mut graphic = Self::between(
            id,
            TemplatePrimitive::Line,
            [i64::from(x), i64::from(y)],
            [i64::from(right), i64::from(bottom)],
            paper,
        )?;
        graphic.shape = TemplateGraphicShape::Polyline(
            points.into_iter().map(|p| [p[0] - x, p[1] - y]).collect(),
        );
        graphic.validate(paper)?;
        Ok(graphic)
    }
    /// Create artwork between two signed paper points, in micrometres.
    /// Reverse drags normalize bounds while retaining line endpoint order.
    /// # Errors
    /// Rejects negative, collapsed, overflowing or out-of-paper geometry.
    pub fn between(
        id: TemplateGraphicId,
        kind: TemplatePrimitive,
        start: [i64; 2],
        end: [i64; 2],
        paper: &SheetPaper,
    ) -> Result<Self, TemplateError> {
        let point = |p: [i64; 2]| -> Result<[u32; 2], TemplateError> {
            Ok([
                u32::try_from(p[0]).map_err(|_| TemplateError::Graphic)?,
                u32::try_from(p[1]).map_err(|_| TemplateError::Graphic)?,
            ])
        };
        let (start, end) = if kind == TemplatePrimitive::Circle {
            let as_point = |[x, y]: [i64; 2]| DrawingPoint { x, y };
            let [a, b] = crate::DrawingRectangle::from_radius_point(as_point(start), as_point(end))
                .map_err(|_| TemplateError::Graphic)?
                .corners();
            ([a.x, a.y], [b.x, b.y])
        } else {
            (start, end)
        };
        let a = point(start)?;
        let b = point(end)?;
        if a[0] > paper.width || b[0] > paper.width || a[1] > paper.height || b[1] > paper.height {
            return Err(TemplateError::Graphic);
        }
        // Retain the shared engine's exact vertices, adapting only their paper-local carrier.
        let vertices = if matches!(
            kind,
            TemplatePrimitive::Line
                | TemplatePrimitive::Polyline
                | TemplatePrimitive::Rectangle
                | TemplatePrimitive::Polygon(_)
        ) {
            kind.vertices(
                DrawingPoint {
                    x: start[0],
                    y: start[1],
                },
                DrawingPoint {
                    x: end[0],
                    y: end[1],
                },
            )
            .map_err(|_| TemplateError::Graphic)?
            .into_iter()
            .map(|p| point([p.x, p.y]))
            .collect::<Result<Vec<_>, _>>()?
        } else {
            vec![a, b]
        };
        let x = vertices
            .iter()
            .map(|p| p[0])
            .min()
            .expect("primitive vertices");
        let y = vertices
            .iter()
            .map(|p| p[1])
            .min()
            .expect("primitive vertices");
        let right = vertices
            .iter()
            .map(|p| p[0])
            .max()
            .expect("primitive vertices");
        let bottom = vertices
            .iter()
            .map(|p| p[1])
            .max()
            .expect("primitive vertices");
        let bounds = FrameRect {
            x,
            y,
            width: right - x,
            height: bottom - y,
        };
        let shape = match kind {
            TemplatePrimitive::Text => {
                TemplateGraphicShape::Text(vec![TemplateTextRun::Literal("Text".into())])
            }
            TemplatePrimitive::Line
            | TemplatePrimitive::Polyline
            | TemplatePrimitive::Polygon(_) => TemplateGraphicShape::Polyline(
                vertices.into_iter().map(|p| [p[0] - x, p[1] - y]).collect(),
            ),
            TemplatePrimitive::Rectangle => TemplateGraphicShape::Rectangle,
            TemplatePrimitive::Ellipse | TemplatePrimitive::Circle => TemplateGraphicShape::Ellipse,
        };
        let graphic = Self {
            corner_radii: [0; 4],
            text_format: crate::TextFormat::default(),
            id,
            bounds,
            shape,
            font: "sans-serif".into(),
            text_height: 3500,
            stroke_width: 250,
            line_pattern: crate::LinePattern::Solid,
            colour: [40, 60, 70],
        };
        graphic.validate(paper)?;
        Ok(graphic)
    }
    /// Translate the whole object to an exact paper origin, retaining all local content/style.
    /// # Errors
    /// Rejects negative, overflowing or out-of-paper placement without modifying the original.
    pub fn placed_at(&self, origin: [i64; 2], paper: &SheetPaper) -> Result<Self, TemplateError> {
        let mut g = self.clone();
        g.bounds.x = u32::try_from(origin[0]).map_err(|_| TemplateError::Graphic)?;
        g.bounds.y = u32::try_from(origin[1]).map_err(|_| TemplateError::Graphic)?;
        g.validate(paper)?;
        Ok(g)
    }
}
