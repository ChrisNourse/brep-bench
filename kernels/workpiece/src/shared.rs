//! Helpers the case files share: Workpiece's operations, wrapped as a case calls them.

#![allow(unused_imports)]

use crate::Grade;
use crate::scene::{Scene, sound};
use glam::DQuat;
use std::f64::consts::FRAC_PI_2;
use workpiece_boolean::{Op, Solid, combine};
use workpiece_core::math::Point3;
use workpiece_core::math::{from_angle, rotation, rotation_x, rotation_y, rotation_z};
use workpiece_shape::{BlendShape, By, Section, blend_solid, drafted, thicken, thickened};

pub const ID: DQuat = DQuat::IDENTITY;

/// A case's solid, or how building it failed.
pub type Built = Result<Solid, Grade>;

pub fn apply(op: Op, a: &Solid, b: &Solid) -> Built {
    combine(op, a, b)
        .map(|o| o.solid)
        .map_err(|why| Grade::Refused(why.to_string()))
}

pub fn setup<T>(made: anyhow::Result<T>) -> Result<T, Grade> {
    made.map_err(|e| Grade::Crashed(format!("setup: {e:#}")))
}

/// The block between two corners.
pub fn block(s: &mut Scene, lo: [f64; 3], hi: [f64; 3]) -> Built {
    let at = std::array::from_fn(|k| (lo[k] + hi[k]) / 2.0);
    let size = std::array::from_fn(|k| hi[k] - lo[k]);
    setup(s.cube(at, size, ID))
}

/// A cylinder along z, x or y (`axis` 2, 0, 1) from `from` to `to` on
/// that axis, through `at` on the others, its seam turned by `seam`.
pub fn rod(
    s: &mut Scene,
    axis: usize,
    at: [f64; 2],
    from: f64,
    to: f64,
    radius: f64,
    seam: f64,
) -> Built {
    let (turn, base) = match axis {
        0 => (rotation_y(FRAC_PI_2), [from, at[0], at[1]]),
        1 => (rotation_x(-FRAC_PI_2), [at[0], from, at[1]]),
        _ => (ID, [at[0], at[1], from]),
    };
    setup(s.cylinder(base, radius, to - from, turn * rotation_z(seam)))
}

pub fn ball(s: &mut Scene, at: [f64; 3], radius: f64, turn: DQuat) -> Built {
    setup(s.ball(at, radius, turn))
}

/// What turns the y axis solids are turned about into the z axis.
pub fn upright() -> DQuat {
    rotation_x(FRAC_PI_2)
}

/// The torus about z around the origin, turned about z by `seam`.
pub fn torus(s: &mut Scene, major: f64, minor: f64, seam: f64) -> Built {
    setup(s.turned(
        [0.0; 3],
        rotation_z(seam) * upright(),
        &[],
        Some(([major, 0.0], minor)),
        None,
    ))
}

/// The cone about z with its tip at height `tip` and its base of
/// `radius` at height `base`.
pub fn cone(s: &mut Scene, tip: f64, base: f64, radius: f64) -> Built {
    let h = base - tip;
    setup(s.turned(
        [0.0, 0.0, tip],
        upright(),
        &[[0.0, 0.0], [radius, h], [0.0, h]],
        None,
        None,
    ))
}

/// The paraboloid x² + y² = `p`·z about z from its vertex at the origin
/// up to the height `top`, closed flat there.
pub fn paraboloid(s: &mut Scene, p: f64, top: f64) -> Built {
    setup(s.turned(
        [0.0; 3],
        upright(),
        &[],
        None,
        Some([(p * top).sqrt(), top]),
    ))
}

pub fn near(a: f64, b: f64) -> bool {
    (a - b).abs() <= 1e-6
}

/// The edges of `solid` that `take` takes by their start, middle and
/// end.
pub fn pick(solid: &Solid, take: impl Fn(Point3, Point3, Point3) -> bool) -> Vec<usize> {
    (0..solid.edges.len())
        .filter(|&e| {
            let edge = &solid.edges[e];
            take(
                edge.point(edge.range.0),
                edge.point(edge.middle()),
                edge.point(edge.range.1),
            )
        })
        .collect()
}

/// The first face along edge `e` of `solid`: the one a chamfer's first
/// distance is across.
pub fn first_face(solid: &Solid, e: usize) -> usize {
    solid
        .faces
        .iter()
        .position(|f| {
            f.loops.iter().flatten().any(|step| {
                matches!(step.walk, workpiece_boolean::model::Walk::Edge { edge, .. } if edge == e)
            })
        })
        .unwrap_or(0)
}

/// Whether face `f` of `solid` faces up.
pub fn is_top(solid: &Solid, f: usize) -> bool {
    let face = &solid.faces[f];
    let (u, v) = face.surface.domain();
    let (_, du, dv) = face
        .surface
        .derivatives_at((u.0 + u.1) / 2.0, (v.0 + v.1) / 2.0);
    du.cross(dv).normalize_or_zero().z.abs() > 0.99
}

pub fn round(radius: f64) -> BlendShape {
    growing(radius, radius)
}

/// A round whose radius grows from `from` at its edge's start to `to`.
pub fn growing(from: f64, to: f64) -> BlendShape {
    BlendShape::Fillet {
        by: By::Radius,
        size: from,
        until: (from != to).then_some(to),
        section: Section::Circular,
        rho: 0.5,
    }
}

pub fn flat(first: f64, second: f64) -> BlendShape {
    BlendShape::Chamfer { first, second }
}

/// `solid` with its edges `edges` blended: refused where the kernel
/// says it cannot.
pub fn blended(solid: &Solid, edges: &[usize], shape: &BlendShape, corners: bool) -> Built {
    if edges.is_empty() {
        return Err(Grade::Crashed("setup: no edge to blend was found".into()));
    }
    blend_solid(solid, "blend", edges, shape, corners)
        .map_err(|why| Grade::Refused(format!("{why:#}")))
}

/// The faces of `solid` that are where `at` says: all along their
/// edges, and in their middle.
pub fn faces_at(solid: &Solid, at: impl Fn(Point3) -> bool) -> Vec<usize> {
    (0..solid.faces.len())
        .filter(|&f| {
            let face = &solid.faces[f];
            let mut seen = Vec::new();
            for step in face.loops.iter().flatten() {
                let (a, b) = solid.span(step);
                for k in [0.0, 0.3, 0.7, 1.0] {
                    seen.push(step.pcurve.point_at(a + (b - a) * k));
                }
            }
            let Some(&first) = seen.first() else {
                return false;
            };
            let middle = seen.iter().fold(first * 0.0, |sum, uv| sum + *uv) / seen.len() as f64;
            seen.push(middle);
            seen.iter().all(|uv| at(face.surface.point_at(uv.x, uv.y)))
        })
        .collect()
}

/// The L-shaped plate of the offset and shell cases, 8 high.
pub fn l_plate(s: &mut Scene) -> Built {
    let long = block(s, [0.0, 0.0, 0.0], [20.0, 5.0, 8.0])?;
    let short = block(s, [0.0, 5.0, 0.0], [5.0, 15.0, 8.0])?;
    apply(Op::Union, &long, &short)
}

/// Solids put together by hand, face by face, where a case gives the
/// surface itself; and outlines to sweep, side by side.
pub mod hand {
    use std::sync::Arc;

    use workpiece_boolean::Solid;
    use workpiece_boolean::model::{Edge, Face, Use, Vertex, Walk};
    use workpiece_core::math::{Point2, Point3};
    use workpiece_core::world::topo::{Curve2, Curve3, NurbsError, NurbsSurface};
    use workpiece_shape::swept::{Sides, Weighted};

    /// How close what is put together here is to what it stands for:
    /// its curves and surfaces are the very ones.
    const FINE: f64 = 1e-9;

    /// A solid in the making.
    #[derive(Default)]
    pub struct Hand {
        /// What there is of it.
        pub solid: Solid,
    }

    impl Hand {
        /// A vertex at `point`.
        pub fn vertex(&mut self, point: Point3) -> usize {
            self.solid.vertices.push(Vertex {
                point,
                tolerance: FINE,
                name: None,
            });
            self.solid.vertices.len() - 1
        }

        /// An edge all along `curve`, between the vertices `ends`.
        pub fn edge(&mut self, curve: Curve3, ends: [usize; 2]) -> usize {
            self.solid.edges.push(Edge {
                range: curve.domain(),
                curve: Arc::new(curve),
                ends,
                tolerance: FINE,
                name: None,
                also: Vec::new(),
            });
            self.solid.edges.len() - 1
        }

        /// A step along `edge` (or against it, `reversed`) where the
        /// edge runs straight in its face's (u, v), from `from` at its
        /// start to `to` at its end.
        pub fn step(
            &self,
            edge: usize,
            reversed: bool,
            from: Point2,
            to: Point2,
        ) -> Result<Use, NurbsError> {
            let (a, b) = self.solid.edges[edge].range;
            Ok(Use {
                walk: Walk::Edge { edge, reversed },
                pcurve: Arc::new(Curve2::new(1, vec![a, a, b, b], vec![from, to], None)?),
            })
        }

        /// A step that stays at `vertex`, where a side of the face's
        /// surface is that one point, from `from` to `to` in (u, v).
        pub fn pole(&self, vertex: usize, from: Point2, to: Point2) -> Result<Use, NurbsError> {
            let pcurve = Curve2::line(from, to)?;
            Ok(Use {
                walk: Walk::Pole {
                    vertex,
                    range: pcurve.domain(),
                },
                pcurve: Arc::new(pcurve),
            })
        }

        /// A face on `surface`, which faces out of the solid, within
        /// the loop `steps`.
        pub fn face(&mut self, surface: NurbsSurface, steps: Vec<Use>) {
            self.solid.faces.push(Face {
                surface: Arc::new(surface),
                outward: true,
                loops: vec![steps],
                tolerance: FINE,
                name: None,
                also: Vec::new(),
                smooth: Vec::new(),
            });
        }

        /// A flat face within the edges of `ring` (each walked along
        /// itself or against, one after the other with the face on the
        /// left), which lie in a plane along `x` and `y`: it faces out
        /// of the solid along x × y. Each edge's curve in the plane is
        /// its own, laid flat.
        pub fn flat(
            &mut self,
            ring: &[(usize, bool)],
            x: Point3,
            y: Point3,
        ) -> Result<(), NurbsError> {
            let curves: Vec<Arc<Curve3>> = ring
                .iter()
                .map(|r| self.solid.edges[r.0].curve.clone())
                .collect();
            let origin = curves
                .first()
                .and_then(|c| c.control_points().first().copied())
                .unwrap_or(Point3::ZERO);
            let flat = |p: Point3| Point2::new((p - origin).dot(x), (p - origin).dot(y));
            let (mut low, mut high) = (Point2::INFINITY, Point2::NEG_INFINITY);
            for p in curves.iter().flat_map(|c| c.control_points()) {
                (low, high) = (low.min(flat(*p)), high.max(flat(*p)));
            }
            let pad = (high - low).length() * 0.1;
            let (low, high) = (low - Point2::splat(pad), high + Point2::splat(pad));
            let place = |u: f64, v: f64| origin + x * u + y * v;
            let surface = NurbsSurface::new(
                1,
                1,
                vec![low.x, low.x, high.x, high.x],
                vec![low.y, low.y, high.y, high.y],
                2,
                2,
                vec![
                    place(low.x, low.y),
                    place(low.x, high.y),
                    place(high.x, low.y),
                    place(high.x, high.y),
                ],
                None,
            )?;
            let mut steps = Vec::new();
            for (&(edge, reversed), curve) in ring.iter().zip(&curves) {
                let pcurve = Curve2::new(
                    curve.degree(),
                    curve.knots().to_vec(),
                    curve.control_points().iter().map(|p| flat(*p)).collect(),
                    Some(curve.weights().to_vec()),
                )?;
                steps.push(Use {
                    walk: Walk::Edge { edge, reversed },
                    pcurve: Arc::new(pcurve),
                });
            }
            self.face(surface, steps);
            Ok(())
        }
    }

    /// The side of `surface` (its knots clamped) along u where v is
    /// least or (`last`) most, or `along_v` where u is: the curve of
    /// its outermost row of control points.
    fn border(surface: &NurbsSurface, along_v: bool, last: bool) -> Result<Curve3, NurbsError> {
        let (du, dv) = surface.degrees();
        let (ku, kv) = surface.knots();
        let (nu, nv) = surface.counts();
        let weights = surface.weights();
        let (degree, knots, count) = if along_v { (dv, kv, nv) } else { (du, ku, nu) };
        let at = |k: usize| match (along_v, last) {
            (false, false) => (k, 0),
            (false, true) => (k, nv - 1),
            (true, false) => (0, k),
            (true, true) => (nu - 1, k),
        };
        let points = (0..count).map(|k| {
            let (i, j) = at(k);
            surface.control_point(i, j)
        });
        let weights = (0..count).map(|k| {
            let (i, j) = at(k);
            weights[i * nv + j]
        });
        Curve3::new(
            degree,
            knots.to_vec(),
            points.collect(),
            Some(weights.collect()),
        )
    }

    /// The block under `top`: a surface with clamped knots that is a
    /// height over a rectangle of the xy plane, above it everywhere,
    /// its x growing with u alone and its y with v alone. The block's
    /// floor is flat at z = 0 and its four sides are upright, each the
    /// flat region between the floor and a side of `top`.
    pub fn under(top: NurbsSurface) -> Result<Solid, NurbsError> {
        let ((u0, u1), (v0, v1)) = top.domain();
        let mut hand = Hand::default();
        // Around the rectangle from where u and v are least.
        let corners = [(u0, v0), (u1, v0), (u1, v1), (u0, v1)].map(|(u, v)| top.point_at(u, v));
        let feet = corners.map(|p| Point3::new(p.x, p.y, 0.0));
        let t = corners.map(|p| hand.vertex(p));
        let f = feet.map(|p| hand.vertex(p));
        let rim = [
            hand.edge(border(&top, false, false)?, [t[0], t[1]]),
            hand.edge(border(&top, true, true)?, [t[1], t[2]]),
            hand.edge(border(&top, false, true)?, [t[3], t[2]]),
            hand.edge(border(&top, true, false)?, [t[0], t[3]]),
        ];
        let mut up = [0; 4];
        for k in 0..4 {
            up[k] = hand.edge(Curve3::line(feet[k], corners[k])?, [f[k], t[k]]);
        }
        let floor = [
            hand.edge(Curve3::line(feet[0], feet[1])?, [f[0], f[1]]),
            hand.edge(Curve3::line(feet[1], feet[2])?, [f[1], f[2]]),
            hand.edge(Curve3::line(feet[3], feet[2])?, [f[3], f[2]]),
            hand.edge(Curve3::line(feet[0], feet[3])?, [f[0], f[3]]),
        ];
        let uv = Point2::new;
        let steps = vec![
            hand.step(rim[0], false, uv(u0, v0), uv(u1, v0))?,
            hand.step(rim[1], false, uv(u1, v0), uv(u1, v1))?,
            hand.step(rim[2], true, uv(u0, v1), uv(u1, v1))?,
            hand.step(rim[3], true, uv(u0, v0), uv(u0, v1))?,
        ];
        hand.face(top, steps);
        let (x, y, z) = (Point3::X, Point3::Y, Point3::Z);
        hand.flat(
            &[
                (floor[0], false),
                (up[1], false),
                (rim[0], true),
                (up[0], true),
            ],
            x,
            z,
        )?;
        hand.flat(
            &[
                (floor[1], false),
                (up[2], false),
                (rim[1], true),
                (up[1], true),
            ],
            y,
            z,
        )?;
        hand.flat(
            &[
                (floor[2], true),
                (up[3], false),
                (rim[2], false),
                (up[2], true),
            ],
            -x,
            z,
        )?;
        hand.flat(
            &[
                (floor[3], true),
                (up[0], false),
                (rim[3], false),
                (up[3], true),
            ],
            -y,
            z,
        )?;
        hand.flat(
            &[
                (floor[3], false),
                (floor[2], false),
                (floor[1], true),
                (floor[0], true),
            ],
            x,
            -y,
        )?;
        hand.solid.settle();
        Ok(hand.solid)
    }

    /// The unit circle about z as a rational quadratic: its nine
    /// control points with their weights, and its knots.
    fn around() -> ([(Point2, f64); 9], Vec<f64>) {
        let w = std::f64::consts::FRAC_1_SQRT_2;
        let c = |x: f64, y: f64, w: f64| (Point2::new(x, y), w);
        let points = [
            c(1.0, 0.0, 1.0),
            c(1.0, 1.0, w),
            c(0.0, 1.0, 1.0),
            c(-1.0, 1.0, w),
            c(-1.0, 0.0, 1.0),
            c(-1.0, -1.0, w),
            c(0.0, -1.0, 1.0),
            c(1.0, -1.0, w),
            c(1.0, 0.0, 1.0),
        ];
        let knots = vec![
            0.0, 0.0, 0.0, 0.25, 0.25, 0.5, 0.5, 0.75, 0.75, 1.0, 1.0, 1.0,
        ];
        (points, knots)
    }

    /// The ball of `radius` about the origin as one face: the
    /// biquadratic sphere of 9 × 5 control points, around the z axis
    /// and from the south pole to the north, closed on its seam and at
    /// its two poles.
    pub fn ball(radius: f64) -> Result<Solid, NurbsError> {
        let w = std::f64::consts::FRAC_1_SQRT_2;
        let meridian = [
            (0.0, -1.0, 1.0),
            (1.0, -1.0, w),
            (1.0, 0.0, 1.0),
            (1.0, 1.0, w),
            (0.0, 1.0, 1.0),
        ];
        let (circle, knots) = around();
        let (mut points, mut weights) = (Vec::new(), Vec::new());
        for (c, wc) in circle {
            for (rho, z, wm) in meridian {
                points.push(Point3::new(rho * c.x, rho * c.y, z) * radius);
                weights.push(wc * wm);
            }
        }
        let surface = NurbsSurface::new(
            2,
            2,
            knots,
            vec![0.0, 0.0, 0.0, 0.5, 0.5, 1.0, 1.0, 1.0],
            9,
            5,
            points,
            Some(weights),
        )?;
        let mut hand = Hand::default();
        let south = hand.vertex(Point3::new(0.0, 0.0, -radius));
        let north = hand.vertex(Point3::new(0.0, 0.0, radius));
        let seam = hand.edge(border(&surface, true, false)?, [south, north]);
        let uv = Point2::new;
        let steps = vec![
            hand.pole(south, uv(0.0, 0.0), uv(1.0, 0.0))?,
            hand.step(seam, false, uv(1.0, 0.0), uv(1.0, 1.0))?,
            hand.pole(north, uv(1.0, 1.0), uv(0.0, 1.0))?,
            hand.step(seam, true, uv(0.0, 0.0), uv(0.0, 1.0))?,
        ];
        hand.face(surface, steps);
        hand.solid.settle();
        Ok(hand.solid)
    }

    /// The cone on the disk of `radius` about z at z = 0 with its apex
    /// at `height`: its side one face of 9 × 2 control points, around
    /// the axis and up to the apex, where its whole upper side is one
    /// point; and the flat disk under it.
    pub fn cone(radius: f64, height: f64) -> Result<Solid, NurbsError> {
        let (circle, knots) = around();
        let apex = Point3::new(0.0, 0.0, height);
        let (mut points, mut weights) = (Vec::new(), Vec::new());
        for (c, w) in circle {
            points.extend([Point3::new(c.x, c.y, 0.0) * radius, apex]);
            weights.extend([w, w]);
        }
        let surface = NurbsSurface::new(
            2,
            1,
            knots,
            vec![0.0, 0.0, 1.0, 1.0],
            9,
            2,
            points,
            Some(weights),
        )?;
        let mut hand = Hand::default();
        let foot = hand.vertex(Point3::new(radius, 0.0, 0.0));
        let tip = hand.vertex(apex);
        let rim = hand.edge(border(&surface, false, false)?, [foot, foot]);
        let seam = hand.edge(border(&surface, true, false)?, [foot, tip]);
        let uv = Point2::new;
        let steps = vec![
            hand.step(rim, false, uv(0.0, 0.0), uv(1.0, 0.0))?,
            hand.step(seam, false, uv(1.0, 0.0), uv(1.0, 1.0))?,
            hand.pole(tip, uv(1.0, 1.0), uv(0.0, 1.0))?,
            hand.step(seam, true, uv(0.0, 0.0), uv(0.0, 1.0))?,
        ];
        hand.face(surface, steps);
        hand.flat(&[(rim, true)], Point3::X, -Point3::Y)?;
        hand.solid.settle();
        Ok(hand.solid)
    }

    /// An outline to sweep, side after side.
    #[derive(Default)]
    pub struct Sided {
        /// Its sides.
        pub sides: Sides,
        /// Their control points.
        pub points: Weighted,
    }

    impl Sided {
        /// A straight side.
        pub fn line(&mut self, from: Point2, to: Point2) {
            self.sides.push((1, vec![0.0, 0.0, 1.0, 1.0], 2));
            self.points.extend([(from, 1.0), (to, 1.0)]);
        }

        /// An arc of less than half the circle of `radius` about
        /// `centre`, between the directions `from` and `to` from the
        /// centre (each of length 1).
        pub fn arc(&mut self, centre: Point2, radius: f64, from: Point2, to: Point2) {
            let cos = from.dot(to);
            self.sides.push((2, vec![0.0, 0.0, 0.0, 1.0, 1.0, 1.0], 3));
            self.points.extend([
                (centre + from * radius, 1.0),
                (
                    centre + (from + to) * (radius / (1.0 + cos)),
                    ((1.0 + cos) / 2.0).sqrt(),
                ),
                (centre + to * radius, 1.0),
            ]);
        }

        /// A Bézier side through its control points `hull`.
        pub fn bezier(&mut self, hull: &[Point2]) {
            let degree = hull.len().saturating_sub(1);
            let mut knots = vec![0.0; degree + 1];
            knots.extend(std::iter::repeat_n(1.0, degree + 1));
            self.sides.push((degree, knots, hull.len()));
            self.points.extend(hull.iter().map(|p| (*p, 1.0)));
        }
    }
}

/// The solid the outline with these `sides`, whose control points are
/// `at` each share of the way, makes carried straight from `from` to
/// `to` with its y along `up`.
pub fn carried(
    sides: &workpiece_shape::swept::Sides,
    at: &dyn Fn(f64) -> workpiece_shape::swept::Weighted,
    from: Point3,
    to: Point3,
    up: Point3,
    size: f64,
) -> Built {
    use workpiece_core::world::topo::Curve3;
    use workpiece_shape::swept::{Outline, swept};
    let path = Curve3::line(from, to).map_err(|e| Grade::Crashed(format!("setup: {e}")))?;
    let outline = Outline {
        sides: sides.clone(),
        at,
    };
    swept("carried", &outline, &path, (0.0, 1.0), up, size)
        .map_err(|why| Grade::Refused(format!("{why:#}")))
}

/// What is put together by hand, or how that failed.
pub fn handmade(made: Result<Solid, workpiece_core::world::topo::NurbsError>) -> Built {
    made.map_err(|e| Grade::Crashed(format!("setup: {e}")))
}

/// The surface over an even or uneven grid: of `degrees` and `knots`
/// along x and y, its control point (i, j) at `xs[i]`, `ys[j]` and the
/// height `heights[i][j]`, with the weight `weights[j]` (the same along
/// x).
pub fn graph(
    degrees: (usize, usize),
    knots: (Vec<f64>, Vec<f64>),
    xs: &[f64],
    ys: &[f64],
    heights: &dyn Fn(usize, usize) -> f64,
    weights: Option<&[f64]>,
) -> Result<workpiece_core::world::topo::NurbsSurface, Grade> {
    let mut points = Vec::new();
    let mut all = Vec::new();
    for (i, x) in xs.iter().enumerate() {
        for (j, y) in ys.iter().enumerate() {
            points.push(Point3::new(*x, *y, heights(i, j)));
            all.push(weights.map_or(1.0, |w| w[j]));
        }
    }
    workpiece_core::world::topo::NurbsSurface::new(
        degrees.0,
        degrees.1,
        knots.0,
        knots.1,
        xs.len(),
        ys.len(),
        points,
        Some(all),
    )
    .map_err(|e| Grade::Crashed(format!("setup: {e}")))
}

/// The knots of one Bézier piece of `degree`.
pub fn bezier_knots(degree: usize) -> Vec<f64> {
    let mut knots = vec![0.0; degree + 1];
    knots.extend(std::iter::repeat_n(1.0, degree + 1));
    knots
}

/// The block under the bicubic Bézier dome of brep-bench's nurbs cases.
pub fn bezier_dome() -> Built {
    let heights = [
        [4.0, 6.0, 7.0, 5.0],
        [6.0, 14.0, 12.0, 7.0],
        [5.0, 13.0, 16.0, 8.0],
        [3.0, 6.0, 8.0, 6.0],
    ];
    let grid: Vec<f64> = (0..4).map(|k| 20.0 * f64::from(k) / 3.0).collect();
    let top = graph(
        (3, 3),
        (bezier_knots(3), bezier_knots(3)),
        &grid,
        &grid,
        &|i, j| heights[i][j],
        None,
    )?;
    handmade(hand::under(top))
}

/// The block on the square of half side 12 under a barrel vault: an
/// arch of radius 15 about the line y = 0, z = 1, as a surface straight
/// along x and one weighted quadratic arc along y.
pub fn barrel_vault() -> Built {
    let top = graph(
        (1, 2),
        (bezier_knots(1), bezier_knots(2)),
        &[-12.0, 12.0],
        &[-12.0, 0.0, 12.0],
        &|_, j| [10.0, 26.0, 10.0][j],
        Some(&[1.0, 0.6, 1.0]),
    )?;
    handmade(hand::under(top))
}
