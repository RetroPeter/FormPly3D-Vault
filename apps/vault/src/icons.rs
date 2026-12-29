//! The pictograms of FormPly3D (style "Variante E"), taken over unchanged so both programs
//! look alike; plus a few only the Vault needs (at the end of the enum).
//! Every icon sits on a 24 × 24 grid. In the base colour, the part a function makes or
//! changes is drawn in a muted red; in a state colour everything has one colour.

use egui::{Color32, Painter, Pos2, Rect, Shape, Stroke, pos2, vec2};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
#[allow(dead_code)] // the full FormPly set; the Vault uses a part of it
pub enum Icon {
    Sketch,
    Line,
    Rectangle,
    Circle,
    Done,
    Cancel,
    Extrude,
    Fillet,
    Undo,
    Redo,
    Fit,
    Layers,
    Open,
    Save,
    Export,
    New,
    Info,
    ViewTop,
    ViewFront,
    ViewIso,
    Pull,
    Dimension,
    HorizVert,
    Parallel,
    Perpendicular,
    Equal,
    Cloud,
    Revolve,
    Chamfer,
    Shell,
    Mirror,
    Pattern,
    Measure,
    Arc,
    Trim,
    Recent,
    Settings,
    Pointer,
    Move,
    Slot,
    Polygon,
    Offset,
    Corner,
    Slicer,
    Section,
    Import,
    Eye,
    Volume,
    Thread,
    Spline,
    Text,
    Project,
    Combine,
    Scale,
    Split,
    OffsetFace,
    Emboss,
    Loft,
    Sweep,
    Plane,
    EyeOff,
    Trash,
    Templates,
    Tips,
    Picture,
    Extend,
    Break,
    Construction,
    Lock,
    Tangent,
    Coincident,
    Midpoint,
    Concentric,
    Wire,
    XRay,
    Primitive,
    ZoomSel,
    Isolate,
    Align,
    Magnet,
    Folder,
    Pin,
    // ---- only in the Vault ----
    Search,
    Star,
    StarFilled,
    Copies,
    Reveal,
    Refresh,
    Keyboard,
    Tag,
    Cube,
    Join,
    /// “⋯”: a menu.
    Dots,
}

struct Pen<'a> {
    p: &'a Painter,
    r: Rect,
    s: Stroke,
    /// How strongly faces are tinted (1 = as given).
    tint: f32,
}

impl Pen<'_> {
    fn at(&self, x: f32, y: f32) -> Pos2 {
        self.r.min + vec2(x, y) * (self.r.width() / 24.0)
    }
    fn line(&self, pts: &[(f32, f32)]) {
        let pts: Vec<Pos2> = pts.iter().map(|&(x, y)| self.at(x, y)).collect();
        self.p.add(Shape::line(pts, self.s));
    }
    fn closed(&self, pts: &[(f32, f32)]) {
        let pts: Vec<Pos2> = pts.iter().map(|&(x, y)| self.at(x, y)).collect();
        self.p.add(Shape::closed_line(pts, self.s));
    }
    /// A dashed polyline (guide lines, hidden edges).
    fn dashed(&self, pts: &[(f32, f32)]) {
        let pts: Vec<Pos2> = pts.iter().map(|&(x, y)| self.at(x, y)).collect();
        self.p.extend(Shape::dashed_line(&pts, self.s, self.r.width() / 8.0, self.r.width() / 9.0));
    }

    fn circle(&self, x: f32, y: f32, r: f32) {
        self.p.circle_stroke(self.at(x, y), r * self.r.width() / 24.0, self.s);
    }
    fn dot(&self, x: f32, y: f32, r: f32) {
        self.p.circle_filled(self.at(x, y), r * self.r.width() / 24.0, self.s.color);
    }
    fn arc(&self, cx: f32, cy: f32, r: f32, a0: f32, a1: f32) {
        self.line(&arc_points(cx, cy, r, a0, a1));
    }
    /// A face: filled with a light tint of the pen's colour (`shade` 0..1, darker = more), no outline.
    fn fill(&self, pts: &[(f32, f32)], shade: f32) {
        let pts: Vec<Pos2> = pts.iter().map(|&(x, y)| self.at(x, y)).collect();
        self.p.add(Shape::convex_polygon(pts, self.s.color.gamma_multiply(shade * self.tint), Stroke::NONE));
    }
    /// A face with its outline.
    fn face(&self, pts: &[(f32, f32)], shade: f32) {
        self.fill(pts, shade);
        self.closed(pts);
    }
    /// A block seen from above at an angle (the solid tools' body): the top's middle at
    /// (`cx`, `ty`), `w` to each side, `h` high. Faces tinted lighter on top, darker on the right.
    fn block(&self, cx: f32, ty: f32, w: f32, h: f32) {
        let (l, t, r, b) = ((cx - w, ty), (cx, ty - w / 2.0), (cx + w, ty), (cx, ty + w / 2.0));
        let down = |(x, y): (f32, f32)| (x, y + h);
        self.fill(&[l, b, down(b), down(l)], 0.16);
        self.fill(&[b, r, down(r), down(b)], 0.26);
        self.fill(&[l, t, r, b], 0.06);
        self.closed(&[l, t, r, down(r), down(b), down(l)]);
        self.line(&[l, b, r]);
        self.line(&[b, down(b)]);
    }
}

fn arc_points(cx: f32, cy: f32, r: f32, a0: f32, a1: f32) -> Vec<(f32, f32)> {
    let n = 18;
    (0..=n)
        .map(|i| {
            let a = a0 + (a1 - a0) * i as f32 / n as f32;
            (cx + r * a.cos(), cy + r * a.sin())
        })
        .collect()
}

pub fn paint(p: &Painter, rect: Rect, icon: Icon, color: Color32) {
    let side = rect.width().min(rect.height());
    let r = Rect::from_center_size(rect.center(), vec2(side, side));
    let width = (side / 24.0 * 1.7).max(1.2);
    let pen = Pen { p, r, s: Stroke::new(width, color), tint: 1.0 };
    // the part a tool makes or changes, in the accent; one colour when the
    // icon is already drawn in a state colour (active, disabled, dimmed)
    let hi = if color == crate::style::pal().icon { crate::style::pal().icon_accent } else { color };
    let acc = Pen { p, r, s: Stroke::new(width, hi), tint: 0.9 };
    use std::f32::consts::PI;
    match icon {
        Icon::Sketch => {
            // a pencil on a sketch plane
            pen.face(&[(2.5, 17.0), (12.0, 12.5), (21.5, 17.0), (12.0, 21.5)], 0.1);
            acc.line(&[(8.0, 16.0), (8.8, 12.6), (17.5, 3.9), (20.1, 6.5), (11.4, 15.2), (8.0, 16.0)]);
            acc.line(&[(15.6, 5.8), (18.2, 8.4)]);
        }
        Icon::Line => {
            pen.line(&[(5.0, 19.0), (19.0, 5.0)]);
            acc.dot(5.0, 19.0, 2.2);
            acc.dot(19.0, 5.0, 2.2);
        }
        Icon::Rectangle => {
            pen.face(&[(4.0, 6.0), (20.0, 6.0), (20.0, 18.0), (4.0, 18.0)], 0.08);
            acc.dot(4.0, 6.0, 2.2);
            acc.dot(20.0, 18.0, 2.2);
        }
        Icon::Circle => {
            pen.circle(12.0, 12.0, 8.0);
            acc.line(&[(12.0, 12.0), (17.66, 6.34)]);
            acc.dot(12.0, 12.0, 1.8);
        }
        Icon::Done => pen.line(&[(5.0, 12.5), (10.0, 17.5), (19.0, 7.0)]),
        Icon::Cancel => {
            pen.line(&[(6.0, 6.0), (18.0, 18.0)]);
            pen.line(&[(18.0, 6.0), (6.0, 18.0)]);
        }
        Icon::Extrude => {
            // a sketch region rising into a body
            pen.dashed(&[(4.0, 16.0), (4.0, 8.0), (12.0, 4.0), (20.0, 8.0), (20.0, 16.0)]);
            acc.face(&[(4.0, 16.0), (12.0, 20.0), (20.0, 16.0), (12.0, 12.0)], 0.25);
            acc.line(&[(12.0, 16.0), (12.0, 5.5)]);
            acc.line(&[(9.0, 8.5), (12.0, 5.5), (15.0, 8.5)]);
        }
        Icon::Fillet => {
            // a corner rounded off
            let mut body = vec![(4.0, 20.0), (4.0, 12.0)];
            body.extend(arc_points(12.0, 12.0, 8.0, PI, 1.5 * PI));
            body.extend([(20.0, 4.0), (20.0, 20.0)]);
            pen.fill(&body, 0.12);
            pen.line(&[(4.0, 12.0), (4.0, 20.0), (20.0, 20.0), (20.0, 4.0), (12.0, 4.0)]);
            acc.arc(12.0, 12.0, 8.0, PI, 1.5 * PI);
            acc.dot(4.0, 12.0, 1.4);
            acc.dot(12.0, 4.0, 1.4);
        }
        Icon::Undo => {
            pen.arc(13.0, 13.0, 6.5, 1.0 * PI, 2.25 * PI);
            pen.line(&[(3.5, 10.0), (6.5, 13.5), (10.0, 10.5)]);
        }
        Icon::Redo => {
            pen.arc(11.0, 13.0, 6.5, 0.75 * PI, 2.0 * PI);
            pen.line(&[(20.5, 10.0), (17.5, 13.5), (14.0, 10.5)]);
        }
        Icon::Fit => {
            for (x, y, dx, dy) in [(4.0, 4.0, 1.0, 1.0), (20.0, 4.0, -1.0, 1.0), (4.0, 20.0, 1.0, -1.0), (20.0, 20.0, -1.0, -1.0)] {
                pen.line(&[(x, y + dy * 5.0), (x, y), (x + dx * 5.0, y)]);
            }
            pen.closed(&[(9.0, 9.0), (15.0, 9.0), (15.0, 15.0), (9.0, 15.0)]);
        }
        Icon::Layers => {
            pen.closed(&[(3.0, 9.0), (12.0, 4.5), (21.0, 9.0), (12.0, 13.5)]);
            pen.line(&[(3.0, 13.0), (12.0, 17.5), (21.0, 13.0)]);
            pen.line(&[(3.0, 17.0), (12.0, 21.5), (21.0, 17.0)]);
        }
        Icon::Open => {
            pen.closed(&[(3.0, 6.0), (9.0, 6.0), (11.0, 8.0), (21.0, 8.0), (21.0, 19.0), (3.0, 19.0)]);
            pen.line(&[(3.0, 11.0), (21.0, 11.0)]);
        }
        Icon::Save => {
            pen.closed(&[(4.0, 4.0), (17.0, 4.0), (20.0, 7.0), (20.0, 20.0), (4.0, 20.0)]);
            pen.closed(&[(8.0, 4.0), (15.0, 4.0), (15.0, 9.0), (8.0, 9.0)]);
            pen.closed(&[(7.5, 13.0), (16.5, 13.0), (16.5, 20.0), (7.5, 20.0)]);
        }
        Icon::Export => {
            pen.line(&[(4.0, 14.0), (4.0, 20.0), (20.0, 20.0), (20.0, 14.0)]);
            pen.line(&[(12.0, 15.0), (12.0, 3.5)]);
            pen.line(&[(7.5, 8.0), (12.0, 3.5), (16.5, 8.0)]);
        }
        Icon::New => {
            pen.closed(&[(6.0, 3.0), (14.0, 3.0), (19.0, 8.0), (19.0, 21.0), (6.0, 21.0)]);
            pen.line(&[(14.0, 3.0), (14.0, 8.0), (19.0, 8.0)]);
            pen.line(&[(12.5, 11.0), (12.5, 18.0)]);
            pen.line(&[(9.0, 14.5), (16.0, 14.5)]);
        }
        Icon::Info => {
            pen.circle(12.0, 12.0, 8.5);
            pen.line(&[(12.0, 11.0), (12.0, 16.5)]);
            pen.dot(12.0, 7.8, 1.2);
        }
        Icon::ViewTop => {
            pen.closed(&[(5.0, 5.0), (19.0, 5.0), (19.0, 19.0), (5.0, 19.0)]);
            pen.dot(12.0, 12.0, 2.2);
        }
        Icon::ViewFront => {
            pen.closed(&[(5.0, 8.0), (19.0, 8.0), (19.0, 19.0), (5.0, 19.0)]);
            pen.line(&[(5.0, 8.0), (8.0, 5.0), (22.0, 5.0), (19.0, 8.0)]);
        }
        Icon::ViewIso => {
            pen.closed(&[(12.0, 3.5), (20.0, 8.0), (20.0, 16.0), (12.0, 20.5), (4.0, 16.0), (4.0, 8.0)]);
            pen.line(&[(4.0, 8.0), (12.0, 12.5), (20.0, 8.0)]);
            pen.line(&[(12.0, 12.5), (12.0, 20.5)]);
        }
        Icon::Dimension => {
            pen.line(&[(4.0, 8.0), (4.0, 20.0)]);
            pen.line(&[(20.0, 8.0), (20.0, 20.0)]);
            acc.line(&[(4.0, 13.0), (20.0, 13.0)]);
            acc.line(&[(7.0, 10.5), (4.0, 13.0), (7.0, 15.5)]);
            acc.line(&[(17.0, 10.5), (20.0, 13.0), (17.0, 15.5)]);
        }
        Icon::HorizVert => {
            pen.line(&[(3.0, 18.0), (21.0, 18.0)]);
            pen.line(&[(6.0, 3.0), (6.0, 21.0)]);
            acc.line(&[(11.0, 15.0), (17.0, 15.0)]);
            acc.line(&[(9.0, 7.0), (9.0, 13.0)]);
        }
        Icon::Parallel => {
            pen.line(&[(3.0, 17.0), (13.0, 3.0)]);
            pen.line(&[(11.0, 21.0), (21.0, 7.0)]);
            acc.line(&[(10.5, 13.5), (13.5, 15.5)]);
            acc.line(&[(12.0, 11.5), (15.0, 13.5)]);
        }
        Icon::Perpendicular => {
            pen.line(&[(4.0, 19.0), (20.0, 19.0)]);
            pen.line(&[(12.0, 19.0), (12.0, 4.0)]);
            acc.line(&[(12.0, 14.5), (16.5, 14.5), (16.5, 19.0)]);
        }
        Icon::Equal => {
            pen.line(&[(4.0, 7.0), (20.0, 7.0)]);
            pen.line(&[(4.0, 17.0), (20.0, 17.0)]);
            acc.line(&[(12.0, 4.5), (12.0, 9.5)]);
            acc.line(&[(12.0, 14.5), (12.0, 19.5)]);
        }
        Icon::Revolve => {
            // a profile turned round an axis
            pen.dashed(&[(10.0, 2.5), (10.0, 21.5)]);
            pen.face(&[(12.0, 4.0), (17.0, 4.0), (17.0, 12.0), (12.0, 12.0)], 0.12);
            let ring: Vec<(f32, f32)> = (0..=16).map(|k| { let t = (0.2 + 1.5 * k as f32 / 16.0) * PI; (10.0 + 8.0 * t.cos(), 18.5 + 3.0 * t.sin()) }).collect();
            acc.line(&ring);
            acc.line(&[(12.6, 13.9), (14.7, 16.1), (11.8, 16.8)]);
        }
        Icon::Chamfer => {
            pen.fill(&[(4.0, 20.0), (4.0, 10.0), (10.0, 4.0), (20.0, 4.0), (20.0, 20.0)], 0.12);
            pen.line(&[(4.0, 10.0), (4.0, 20.0), (20.0, 20.0), (20.0, 4.0), (10.0, 4.0)]);
            acc.line(&[(4.0, 10.0), (10.0, 4.0)]);
            acc.dot(4.0, 10.0, 1.4);
            acc.dot(10.0, 4.0, 1.4);
        }
        Icon::Shell => {
            // a body hollowed out, open at the top: the opening and the wall inside
            pen.block(12.0, 9.0, 8.5, 9.0);
            acc.face(&[(5.5, 9.0), (12.0, 5.75), (18.5, 9.0), (12.0, 12.25)], 0.3);
            acc.line(&[(5.5, 9.0), (12.0, 5.75), (18.5, 9.0)]);
        }
        Icon::Mirror => {
            pen.dashed(&[(12.0, 2.5), (12.0, 21.5)]);
            pen.face(&[(9.5, 6.0), (9.5, 18.0), (3.0, 18.0)], 0.12);
            acc.face(&[(14.5, 6.0), (14.5, 18.0), (21.0, 18.0)], 0.2);
        }
        Icon::Pattern => {
            // one body and its copies
            pen.face(&[(3.0, 3.0), (9.0, 3.0), (9.0, 9.0), (3.0, 9.0)], 0.2);
            for (x, y) in [(15.0, 3.0), (3.0, 15.0), (15.0, 15.0)] {
                acc.closed(&[(x, y), (x + 6.0, y), (x + 6.0, y + 6.0), (x, y + 6.0)]);
            }
        }
        Icon::Measure => {
            pen.face(&[(2.5, 15.0), (15.0, 2.5), (21.5, 9.0), (9.0, 21.5)], 0.1);
            for (x, y) in [(6.0, 11.5), (9.0, 8.5), (12.0, 5.5)] {
                acc.line(&[(x, y), (x + 2.5, y + 2.5)]);
            }
        }
        Icon::Arc => {
            pen.arc(12.0, 18.0, 9.0, 1.05 * PI, 1.95 * PI);
            acc.dot(3.2, 16.6, 2.0);
            acc.dot(20.8, 16.6, 2.0);
            acc.dot(12.0, 9.0, 2.0);
        }
        Icon::Extend => {
            pen.line(&[(3.0, 15.0), (12.0, 15.0)]);
            pen.line(&[(20.0, 5.0), (20.0, 21.0)]);
            acc.dashed(&[(12.0, 15.0), (19.0, 15.0)]);
            acc.line(&[(15.5, 11.5), (19.0, 15.0), (15.5, 18.5)]);
        }
        Icon::Break => {
            pen.line(&[(3.0, 12.0), (10.0, 12.0)]);
            pen.line(&[(14.0, 12.0), (21.0, 12.0)]);
            acc.dot(10.0, 12.0, 2.0);
            acc.dot(14.0, 12.0, 2.0);
            acc.line(&[(12.0, 4.0), (12.0, 8.5)]);
            acc.line(&[(12.0, 15.5), (12.0, 20.0)]);
        }
        Icon::Construction => {
            acc.dashed(&[(4.0, 20.0), (20.0, 4.0)]);
            pen.dot(4.0, 20.0, 1.8);
            pen.dot(20.0, 4.0, 1.8);
        }
        Icon::Lock => {
            pen.face(&[(6.0, 11.0), (18.0, 11.0), (18.0, 20.0), (6.0, 20.0)], 0.1);
            pen.arc(12.0, 11.0, 4.0, PI, 2.0 * PI);
            acc.dot(12.0, 15.0, 1.6);
            acc.line(&[(12.0, 15.0), (12.0, 17.5)]);
        }
        Icon::Tangent => {
            pen.circle(12.0, 14.0, 6.0);
            acc.line(&[(3.0, 8.0), (21.0, 8.0)]);
            acc.dot(12.0, 8.0, 1.8);
        }
        Icon::Coincident => {
            pen.line(&[(3.0, 18.0), (12.0, 12.0)]);
            pen.line(&[(12.0, 12.0), (21.0, 16.0)]);
            acc.dot(12.0, 12.0, 2.6);
        }
        Icon::Midpoint => {
            pen.line(&[(3.0, 16.0), (21.0, 16.0)]);
            pen.dot(3.0, 16.0, 1.6);
            pen.dot(21.0, 16.0, 1.6);
            acc.closed(&[(12.0, 12.5), (15.5, 16.0), (12.0, 19.5), (8.5, 16.0)]);
            acc.line(&[(12.0, 4.0), (12.0, 12.5)]);
        }
        Icon::Concentric => {
            pen.circle(12.0, 12.0, 8.5);
            pen.circle(12.0, 12.0, 4.5);
            acc.dot(12.0, 12.0, 2.0);
        }
        Icon::Wire => {
            pen.closed(&[(5.0, 8.0), (14.0, 8.0), (14.0, 19.0), (5.0, 19.0)]);
            pen.line(&[(5.0, 8.0), (10.0, 4.0), (19.0, 4.0), (14.0, 8.0)]);
            pen.line(&[(19.0, 4.0), (19.0, 15.0), (14.0, 19.0)]);
            acc.dashed(&[(10.0, 4.0), (10.0, 15.0), (5.0, 19.0)]);
            acc.dashed(&[(10.0, 15.0), (19.0, 15.0)]);
        }
        Icon::XRay => {
            pen.fill(&[(5.0, 8.0), (14.0, 8.0), (14.0, 19.0), (5.0, 19.0)], 0.1);
            pen.closed(&[(5.0, 8.0), (14.0, 8.0), (14.0, 19.0), (5.0, 19.0)]);
            pen.line(&[(5.0, 8.0), (10.0, 4.0), (19.0, 4.0), (14.0, 8.0)]);
            pen.line(&[(19.0, 4.0), (19.0, 15.0), (14.0, 19.0)]);
            acc.circle(11.0, 12.5, 3.0);
        }
        Icon::Primitive => {
            // ready-made shapes: a block and a ball
            pen.block(9.0, 9.0, 6.0, 7.0);
            acc.circle(17.5, 15.5, 4.5);
            acc.fill(&arc_points(17.5, 15.5, 4.5, 0.0, 2.0 * PI), 0.15);
        }
        Icon::ZoomSel => {
            pen.circle(10.0, 10.0, 6.5);
            pen.line(&[(14.8, 14.8), (20.5, 20.5)]);
            acc.face(&[(7.5, 7.5), (12.5, 7.5), (12.5, 12.5), (7.5, 12.5)], 0.25);
        }
        Icon::Isolate => {
            pen.dashed(&[(3.0, 3.0), (21.0, 3.0), (21.0, 21.0), (3.0, 21.0), (3.0, 3.0)]);
            acc.face(&[(8.0, 8.0), (16.0, 8.0), (16.0, 16.0), (8.0, 16.0)], 0.25);
        }
        Icon::Align => {
            pen.line(&[(3.0, 20.5), (21.0, 20.5)]);
            pen.face(&[(5.0, 12.0), (11.0, 12.0), (11.0, 20.5), (5.0, 20.5)], 0.12);
            acc.face(&[(13.0, 4.0), (19.0, 4.0), (19.0, 10.0), (13.0, 10.0)], 0.2);
            acc.line(&[(16.0, 12.0), (16.0, 18.5)]);
            acc.line(&[(13.5, 16.0), (16.0, 18.5), (18.5, 16.0)]);
        }
        Icon::Magnet => {
            pen.arc(12.0, 11.0, 6.0, 0.0, std::f32::consts::PI);
            pen.line(&[(6.0, 11.0), (6.0, 4.0)]);
            pen.line(&[(18.0, 11.0), (18.0, 4.0)]);
            pen.line(&[(4.0, 7.0), (8.0, 7.0)]);
            pen.line(&[(16.0, 7.0), (20.0, 7.0)]);
        }
        Icon::Folder => {
            pen.closed(&[(3.0, 7.0), (9.0, 7.0), (11.0, 9.0), (21.0, 9.0), (21.0, 19.0), (3.0, 19.0)]);
        }
        Icon::Pin => {
            pen.closed(&[(9.0, 3.0), (15.0, 3.0), (14.0, 10.0), (17.0, 13.0), (7.0, 13.0), (10.0, 10.0)]);
            pen.line(&[(12.0, 13.0), (12.0, 21.0)]);
        }
        Icon::Trim => {
            // the piece between the crossings goes
            pen.line(&[(7.0, 3.0), (7.0, 21.0)]);
            pen.line(&[(17.0, 3.0), (17.0, 21.0)]);
            pen.line(&[(3.0, 15.0), (7.0, 15.0)]);
            pen.line(&[(17.0, 15.0), (21.0, 15.0)]);
            acc.dashed(&[(7.0, 15.0), (17.0, 15.0)]);
            acc.line(&[(10.0, 7.0), (14.0, 11.0)]);
            acc.line(&[(14.0, 7.0), (10.0, 11.0)]);
        }
        Icon::Recent => {
            pen.line(&[(7.0, 10.0), (12.0, 15.0), (17.0, 10.0)]);
        }
        Icon::Move => {
            pen.line(&[(12.0, 3.0), (12.0, 21.0)]);
            pen.line(&[(3.0, 12.0), (21.0, 12.0)]);
            pen.line(&[(9.0, 6.0), (12.0, 3.0), (15.0, 6.0)]);
            pen.line(&[(9.0, 18.0), (12.0, 21.0), (15.0, 18.0)]);
            pen.line(&[(6.0, 9.0), (3.0, 12.0), (6.0, 15.0)]);
            pen.line(&[(18.0, 9.0), (21.0, 12.0), (18.0, 15.0)]);
            acc.dot(12.0, 12.0, 2.6);
        }
        Icon::Slot => {
            pen.arc(8.0, 12.0, 5.0, 0.5 * PI, 1.5 * PI);
            pen.arc(16.0, 12.0, 5.0, -0.5 * PI, 0.5 * PI);
            pen.line(&[(8.0, 7.0), (16.0, 7.0)]);
            pen.line(&[(8.0, 17.0), (16.0, 17.0)]);
            acc.line(&[(8.0, 12.0), (16.0, 12.0)]);
            acc.dot(8.0, 12.0, 1.7);
            acc.dot(16.0, 12.0, 1.7);
        }
        Icon::Polygon => {
            let pts: Vec<(f32, f32)> = (0..6).map(|k| { let a = k as f32 * PI / 3.0; (12.0 + 8.5 * a.cos(), 12.0 + 8.5 * a.sin()) }).collect();
            pen.face(&pts, 0.08);
            acc.dot(20.5, 12.0, 2.0);
            acc.dot(12.0, 12.0, 1.6);
        }
        Icon::Offset => {
            pen.face(&[(8.0, 8.0), (16.0, 8.0), (16.0, 16.0), (8.0, 16.0)], 0.08);
            acc.closed(&[(3.5, 3.5), (20.5, 3.5), (20.5, 20.5), (3.5, 20.5)]);
        }
        Icon::Corner => {
            pen.line(&[(4.0, 20.0), (4.0, 12.0)]);
            pen.line(&[(12.0, 4.0), (20.0, 4.0)]);
            pen.dashed(&[(4.0, 12.0), (4.0, 4.0), (12.0, 4.0)]);
            acc.arc(12.0, 12.0, 8.0, PI, 1.5 * PI);
        }
        Icon::Slicer => {
            pen.closed(&[(5.0, 3.5), (19.0, 3.5), (19.0, 8.0), (5.0, 8.0)]);
            pen.line(&[(12.0, 8.0), (12.0, 11.0)]);
            pen.line(&[(10.0, 11.0), (14.0, 11.0), (12.0, 13.5), (10.0, 11.0)]);
            pen.line(&[(6.0, 20.5), (18.0, 20.5)]);
            pen.line(&[(8.0, 17.5), (16.0, 17.5)]);
        }
        Icon::Section => {
            // a body cut open: the cut face marked
            pen.line(&[(14.0, 7.0), (20.0, 3.5), (20.0, 16.5), (14.0, 20.0)]);
            pen.line(&[(4.0, 7.0), (10.0, 3.5), (20.0, 3.5)]);
            acc.face(&[(4.0, 7.0), (14.0, 7.0), (14.0, 20.0), (4.0, 20.0)], 0.12);
            for k in 0..3 {
                let y = 10.0 + k as f32 * 3.5;
                acc.line(&[(5.5, y + 2.0), (8.5, y - 1.0)]);
                acc.line(&[(9.5, y + 2.0), (12.5, y - 1.0)]);
            }
        }
        Icon::Import => {
            pen.line(&[(12.0, 3.0), (12.0, 14.0)]);
            pen.line(&[(8.0, 10.0), (12.0, 14.0), (16.0, 10.0)]);
            pen.line(&[(4.0, 14.0), (4.0, 20.0), (20.0, 20.0), (20.0, 14.0)]);
        }
        Icon::Spline => {
            pen.line(&[(3.0, 18.0), (6.0, 11.0), (10.0, 7.0), (14.0, 9.0), (17.0, 14.0), (21.0, 6.0)]);
            acc.dot(3.0, 18.0, 1.8);
            acc.dot(10.0, 7.0, 1.8);
            acc.dot(17.0, 14.0, 1.8);
            acc.dot(21.0, 6.0, 1.8);
        }
        Icon::Text => {
            pen.line(&[(5.0, 5.0), (19.0, 5.0)]);
            pen.line(&[(12.0, 5.0), (12.0, 18.0)]);
            acc.line(&[(5.0, 21.0), (19.0, 21.0)]);
        }
        Icon::Project => {
            // an edge of the body projected down onto the sketch
            pen.face(&[(9.0, 3.5), (20.0, 3.5), (20.0, 10.0), (9.0, 10.0)], 0.12);
            pen.dashed(&[(9.0, 10.0), (5.0, 19.0)]);
            pen.dashed(&[(20.0, 10.0), (16.0, 19.0)]);
            acc.line(&[(5.0, 19.0), (16.0, 19.0)]);
        }
        Icon::Combine => {
            // two bodies joined: the overlap marked
            pen.face(&[(3.0, 9.0), (14.0, 9.0), (14.0, 20.0), (3.0, 20.0)], 0.1);
            pen.face(&[(10.0, 4.0), (21.0, 4.0), (21.0, 15.0), (10.0, 15.0)], 0.1);
            acc.face(&[(10.0, 9.0), (14.0, 9.0), (14.0, 15.0), (10.0, 15.0)], 0.35);
        }
        Icon::Scale => {
            pen.face(&[(4.0, 13.0), (11.0, 13.0), (11.0, 20.0), (4.0, 20.0)], 0.12);
            acc.dashed(&[(4.0, 13.0), (4.0, 4.0), (20.0, 4.0), (20.0, 20.0), (11.0, 20.0)]);
            acc.line(&[(11.0, 13.0), (18.0, 6.0)]);
            acc.line(&[(13.5, 6.0), (18.0, 6.0), (18.0, 10.5)]);
        }
        Icon::Split => {
            // a body cut in two by a plane
            pen.block(12.0, 9.0, 8.0, 8.0);
            acc.face(&[(8.0, 5.5), (17.0, 10.0), (17.0, 21.0), (8.0, 16.5)], 0.2);
        }
        Icon::OffsetFace => {
            pen.face(&[(4.0, 9.0), (13.0, 9.0), (13.0, 20.0), (4.0, 20.0)], 0.12);
            acc.line(&[(17.0, 9.0), (17.0, 20.0)]);
            acc.line(&[(13.0, 14.5), (21.0, 14.5)]);
            acc.line(&[(18.5, 12.0), (21.0, 14.5), (18.5, 17.0)]);
        }
        Icon::Emboss => {
            // a plate with a raised part
            pen.block(12.0, 14.0, 9.5, 3.0);
            acc.block(12.0, 10.0, 3.5, 4.0);
        }
        Icon::Loft => {
            pen.face(&[(4.0, 17.0), (12.0, 21.0), (20.0, 17.0), (12.0, 13.0)], 0.12);
            pen.circle(12.0, 5.5, 3.5);
            acc.line(&[(4.0, 17.0), (8.5, 5.5)]);
            acc.line(&[(20.0, 17.0), (15.5, 5.5)]);
        }
        Icon::Sweep => {
            // a profile following a path
            acc.arc(12.0, 24.0, 11.0, 1.2 * PI, 1.8 * PI);
            acc.line(&[(17.6, 16.3), (20.9, 17.5), (20.9, 14.0)]);
            pen.fill(&arc_points(3.5, 17.5, 2.8, 0.0, 2.0 * PI), 0.15);
            pen.circle(3.5, 17.5, 2.8);
        }
        Icon::Plane => {
            acc.face(&[(3.0, 15.0), (10.0, 8.0), (21.0, 8.0), (14.0, 15.0)], 0.2);
            pen.line(&[(12.0, 11.5), (12.0, 3.0)]);
            pen.line(&[(10.0, 5.0), (12.0, 3.0), (14.0, 5.0)]);
        }
        Icon::Thread => {
            // a bolt: shaft with slanted turns
            pen.fill(&[(8.0, 3.0), (16.0, 3.0), (16.0, 21.0), (8.0, 21.0)], 0.12);
            pen.line(&[(8.0, 3.0), (8.0, 21.0)]);
            pen.line(&[(16.0, 3.0), (16.0, 21.0)]);
            for k in 0..5 {
                let y = 5.0 + k as f32 * 3.6;
                acc.line(&[(6.0, y + 1.5), (18.0, y - 1.5)]);
            }
        }
        Icon::Picture => {
            // a framed picture: hills and a sun
            pen.closed(&[(3.5, 5.0), (20.5, 5.0), (20.5, 19.0), (3.5, 19.0)]);
            pen.line(&[(3.5, 16.5), (9.0, 11.0), (13.0, 15.0), (15.5, 12.5), (20.5, 17.0)]);
            pen.circle(15.5, 8.8, 1.6);
        }
        Icon::Volume => {
            // a box on a plate
            pen.closed(&[(4.0, 9.0), (12.0, 5.0), (20.0, 9.0), (12.0, 13.0)]);
            pen.line(&[(4.0, 9.0), (4.0, 16.0), (12.0, 20.0), (20.0, 16.0), (20.0, 9.0)]);
            pen.line(&[(12.0, 13.0), (12.0, 20.0)]);
        }
        Icon::Eye | Icon::EyeOff => {
            pen.arc(12.0, 20.0, 11.0, 1.2595 * PI, 1.7405 * PI);
            pen.arc(12.0, 4.0, 11.0, 0.2595 * PI, 0.7405 * PI);
            pen.circle(12.0, 12.0, 2.8);
            if icon == Icon::EyeOff {
                pen.line(&[(4.0, 20.0), (20.0, 4.0)]);
            }
        }
        Icon::Templates => {
            pen.closed(&[(4.0, 4.0), (11.0, 4.0), (11.0, 11.0), (4.0, 11.0)]);
            pen.closed(&[(13.0, 4.0), (20.0, 4.0), (20.0, 11.0), (13.0, 11.0)]);
            pen.closed(&[(4.0, 13.0), (11.0, 13.0), (11.0, 20.0), (4.0, 20.0)]);
            pen.closed(&[(13.0, 13.0), (20.0, 13.0), (20.0, 20.0), (13.0, 20.0)]);
        }
        Icon::Tips => {
            // a light bulb
            pen.arc(12.0, 10.0, 6.5, 2.5, 6.9);
            pen.line(&[(8.6, 15.4), (9.5, 17.5), (14.5, 17.5), (15.4, 15.4)]);
            pen.line(&[(9.8, 20.0), (14.2, 20.0)]);
        }
        Icon::Trash => {
            // a bin: lid with handle, tapered can with two ribs
            pen.line(&[(4.5, 6.5), (19.5, 6.5)]);
            pen.line(&[(9.5, 6.5), (10.0, 4.0), (14.0, 4.0), (14.5, 6.5)]);
            pen.line(&[(6.5, 6.5), (7.5, 20.0), (16.5, 20.0), (17.5, 6.5)]);
            pen.line(&[(10.3, 10.0), (10.6, 16.5)]);
            pen.line(&[(13.7, 10.0), (13.4, 16.5)]);
        }
        Icon::Pointer => {
            pen.closed(&[(7.0, 4.0), (7.0, 19.0), (11.0, 15.0), (14.0, 21.0), (16.5, 20.0), (13.5, 14.0), (19.0, 14.0)]);
        }
        Icon::Settings => {
            for k in 0..8 {
                let a = k as f32 * PI / 4.0;
                pen.line(&[(12.0 + 7.0 * a.cos(), 12.0 + 7.0 * a.sin()), (12.0 + 9.5 * a.cos(), 12.0 + 9.5 * a.sin())]);
            }
            pen.circle(12.0, 12.0, 6.5);
            pen.circle(12.0, 12.0, 2.5);
        }
        Icon::Cloud => {
            pen.line(&[(7.0, 18.0), (17.5, 18.0)]);
            pen.arc(7.0, 14.0, 4.0, 0.5 * std::f32::consts::PI, 1.5 * std::f32::consts::PI);
            pen.arc(12.0, 11.0, 5.0, 1.05 * std::f32::consts::PI, 1.9 * std::f32::consts::PI);
            pen.arc(17.5, 14.0, 4.0, 1.5 * std::f32::consts::PI, 2.5 * std::f32::consts::PI);
            pen.line(&[(12.0, 20.5), (12.0, 13.5)]);
            pen.line(&[(9.5, 16.0), (12.0, 13.5), (14.5, 16.0)]);
        }
        Icon::Pull => {
            // a body whose top face is pulled up
            pen.block(12.0, 14.0, 8.0, 6.0);
            acc.face(&[(4.0, 14.0), (12.0, 10.0), (20.0, 14.0), (12.0, 18.0)], 0.3);
            acc.line(&[(12.0, 14.0), (12.0, 2.5)]);
            acc.line(&[(9.0, 5.5), (12.0, 2.5), (15.0, 5.5)]);
        }
        // ---- only in the Vault, in the same style ----
        Icon::Search => {
            pen.circle(10.0, 10.0, 6.5);
            pen.line(&[(14.8, 14.8), (20.5, 20.5)]);
        }
        Icon::Star | Icon::StarFilled => {
            let pts: Vec<(f32, f32)> = (0..10)
                .map(|i| {
                    let a = -PI / 2.0 + i as f32 * PI / 5.0;
                    let rr = if i % 2 == 0 { 9.0 } else { 4.0 };
                    (12.0 + rr * a.cos(), 12.6 + rr * a.sin())
                })
                .collect();
            // a star is not convex: a fan of triangles from its centre
            let shade = if icon == Icon::StarFilled { 1.0 } else { 0.06 };
            for k in 0..pts.len() {
                pen.fill(&[(12.0, 12.6), pts[k], pts[(k + 1) % pts.len()]], shade);
            }
            pen.closed(&pts);
        }
        Icon::Copies => {
            // the original grey, the copy red
            pen.face(&[(3.0, 3.5), (14.0, 3.5), (14.0, 14.5), (3.0, 14.5)], 0.1);
            acc.face(&[(9.5, 9.5), (20.5, 9.5), (20.5, 20.5), (9.5, 20.5)], 0.2);
        }
        Icon::Reveal => {
            // into the folder
            pen.fill(&[(3.0, 7.0), (9.0, 7.0), (11.0, 9.0), (21.0, 9.0), (21.0, 19.0), (3.0, 19.0)], 0.1);
            pen.closed(&[(3.0, 7.0), (9.0, 7.0), (11.0, 9.0), (21.0, 9.0), (21.0, 19.0), (3.0, 19.0)]);
            acc.line(&[(8.0, 14.0), (15.5, 14.0)]);
            acc.line(&[(12.8, 11.3), (15.5, 14.0), (12.8, 16.7)]);
        }
        Icon::Refresh => {
            pen.arc(12.0, 12.0, 7.5, -0.3 * PI, 1.3 * PI);
            pen.line(&[(17.8, 3.8), (18.2, 7.6), (14.4, 8.0)]);
        }
        Icon::Keyboard => {
            pen.closed(&[(2.5, 6.5), (21.5, 6.5), (21.5, 17.5), (2.5, 17.5)]);
            for x in [6.0, 9.5, 13.0, 16.5] {
                pen.dot(x, 10.0, 0.9);
            }
            pen.line(&[(7.0, 14.0), (17.0, 14.0)]);
        }
        Icon::Tag => {
            pen.closed(&[(3.5, 11.0), (11.0, 3.5), (20.5, 3.5), (20.5, 13.0), (13.0, 20.5)]);
            pen.dot(16.0, 8.0, 1.6);
        }
        Icon::Cube => pen.block(12.0, 8.0, 8.0, 8.0),
        Icon::Join => {
            pen.face(&[(3.0, 6.0), (21.0, 6.0), (21.0, 18.0), (3.0, 18.0)], 0.08);
            acc.line(&[(7.5, 12.0), (16.5, 12.0)]);
            acc.line(&[(13.5, 9.0), (16.5, 12.0), (13.5, 15.0)]);
        }
        Icon::Dots => {
            for x in [6.0, 12.0, 18.0] {
                pen.dot(x, 12.0, 1.6);
            }
        }
    }
    let _ = pos2;
}

/// Wie ein Symbol gerade erscheint (wie in FormPly3D).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum State {
    /// Grey, the changed part red.
    Normal,
    /// The function is on: everything in the accent red on light pink.
    Active,
    /// Not available.
    #[allow(dead_code)] // part of the shared style; nothing greyed out in the Vault yet
    Disabled,
}

/// Zeichnet ein Symbol im gegebenen Zustand.
pub fn draw(p: &Painter, rect: Rect, icon: Icon, state: State) {
    let color = match state {
        State::Normal => crate::style::pal().icon,
        State::Active => crate::style::pal().accent,
        State::Disabled => crate::style::pal().line,
    };
    paint(p, rect, icon, color);
}

/// An icon button without a frame as in FormPly3D's top bar: 36 × 36 points, the icon
/// 24 points; active red on light pink. Whether it was pressed.
pub fn button(ui: &mut egui::Ui, icon: Icon, tip: &str, active: bool) -> bool {
    let (rect, resp) = ui.allocate_exact_size(vec2(36.0, 36.0), egui::Sense::click());
    let resp = resp.on_hover_text(tip);
    if active {
        ui.painter().rect_filled(rect, 10.0, crate::style::pal().accent_soft);
    } else if resp.hovered() {
        ui.painter().rect_filled(rect, 10.0, crate::style::pal().panel_soft);
    }
    draw(ui.painter(), rect.shrink(6.0), icon, if active { State::Active } else { State::Normal });
    resp.clicked()
}
