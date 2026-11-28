#![doc = " #3DBenchy, built from numbers measured on the reference (its hull's control net, its planes)."]
#![doc = ""]
#![doc = " The hull, closed: Its two sides are the reference's bicubic hull surface"]
#![doc = " (12 × 6 poles, the starboard half) and its mirror image in y = 0, meeting along the stem; its"]
#![doc = " transom is the stern's profile (the sides' first row, in x and z) carried straight across in y,"]
#![doc = " as the reference's is; its keel is the plane z = 0 and its top the plane z = 30, each trimmed by"]
#![doc = " the sides' own edge curves. The six faces are sewn into one solid."]
#![doc = ""]
#![doc = " The deck well, cut from it: the body inside the reference's inner hull surface (16 × 8 poles, the"]
#![doc = " starboard half) and its mirror. Intersecting their extended native side volumes gives the"]
#![doc = " inner stem, rounded to the measured 0.6 mm radius. A measured transom profile closes the stern."]
#![doc = " Measured profiles form the rails and lettering; native solids form the cabin and fittings."]
use super::Refusal;
#[path = "bow_profiles_support.rs"]
mod bow_profiles;
#[path = "keel_glyphs.rs"]
mod keel_glyphs;
#[path = "stern_plaque.rs"]
mod stern_plaque;
#[path = "wall_glyphs.rs"]
mod wall_glyphs;
use brep_kernel::{
    boolean_operation_nary, extrude_profile_brep, face_from_surface, face_from_surface_trimmed, make_arc,
    make_cylinder_brep, make_line, make_polyhedron_brep, revolve_profile_brep, solid_from_sheets, BooleanOperation,
    BrepSolid, NurbsCurve, NurbsSurface, Vec3, Vec4,
};
#[doc = " The hull's starboard half (y ≥ 0): its control net, row i along the length (stern to bow), column j up"]
#[doc = " the side (z = 0 to 30), as the reference has it (all weights 1)."]
const HULL: [[[f64; 3]; 6]; 12] = [
    [
        [-25.0, 6.5, 0.0],
        [-26.577776411, 8.197438249, 3.312625466],
        [-29.696779164, 11.552992644, 9.861137585],
        [-30.074834157, 13.106842064, 19.999488379],
        [-30.024922921, 13.702540856, 26.669409171],
        [-30.0, 14.0, 30.0],
    ],
    [
        [-16.666666667, 7.0, 0.0],
        [-18.032516659, 8.916665307, 3.312625466],
        [-20.732575969, 12.705595301, 9.861137585],
        [-19.332709272, 13.986518411, 19.999488379],
        [-19.333125495, 14.217829383, 26.669409171],
        [-19.333333333, 14.333333333, 30.0],
    ],
    [
        [-6.950266646, 7.582984001, 0.0],
        [-9.028008919, 9.645177099, 3.312625466],
        [-13.135361408, 13.721791442, 9.861137585],
        [-9.055980197, 14.830199028, 19.999488379],
        [-9.101250227, 14.711600888, 26.669409171],
        [-9.123855584, 14.652379513, 30.0],
    ],
    [
        [1.701732888, 8.102103973, 0.0],
        [1.037816404, 10.528944725, 3.312625466],
        [-0.27463657, 15.326407111, 9.861137585],
        [4.895637601, 15.970068154, 19.999488379],
        [4.780903878, 15.379840194, 26.669409171],
        [4.72361218, 15.085112881, 30.0],
    ],
    [
        [3.27390994, 7.905665074, 0.0],
        [3.005333535, 10.396804012, 3.312625466],
        [2.474402446, 15.321373268, 9.861137585],
        [7.734465153, 15.80894762, 19.999488379],
        [7.589591839, 15.160334796, 26.669409171],
        [7.51725009, 14.836453301, 30.0],
    ],
    [
        [6.123037754, 7.141575384, 0.0],
        [6.775069789, 9.591344778, 3.312625466],
        [8.064029173, 14.434133294, 9.861137585],
        [13.322295341, 14.65025381, 19.999488379],
        [13.123645775, 13.963963728, 26.669409171],
        [13.02445113, 13.621268286, 30.0],
    ],
    [
        [7.403741325, 6.573369612, 0.0],
        [8.578258279, 8.917268224, 3.312625466],
        [10.900083848, 13.550767731, 9.861137585],
        [16.069440817, 13.652245095, 19.999488379],
        [15.847519344, 12.986819428, 26.669409171],
        [15.736703991, 12.654542525, 30.0],
    ],
    [
        [9.710346373, 5.165662247, 0.0],
        [11.903177428, 7.092650397, 3.312625466],
        [16.238041387, 10.901986945, 9.861137585],
        [21.178857394, 10.875037432, 19.999488379],
        [20.959823792, 10.320291876, 26.669409171],
        [20.850450483, 10.04328252, 30.0],
    ],
    [
        [10.738472722, 4.32482338, 0.0],
        [13.424884457, 5.94169581, 3.312625466],
        [18.735475703, 9.137984919, 9.861137585],
        [23.539190731, 9.096487916, 19.999488379],
        [23.346744375, 8.631417095, 26.669409171],
        [23.250647271, 8.39918636, 30.0],
    ],
    [
        [12.558866662, 2.37589024, 0.0],
        [16.079465349, 3.243217821, 3.312625466],
        [23.039106093, 4.957780855, 9.861137585],
        [27.626071262, 4.934550766, 19.999488379],
        [27.569636519, 4.685909009, 26.669409171],
        [27.541456119, 4.561751019, 30.0],
    ],
    [
        [13.352594697, 1.266415636, 0.0],
        [17.212347354, 1.69588126, 3.312625466],
        [24.842439349, 2.544863697, 9.861137585],
        [29.351305728, 2.552712852, 19.999488379],
        [29.404550297, 2.430426491, 26.669409171],
        [29.4311377, 2.369363422, 30.0],
    ],
    [
        [14.0, 0.0, 0.0],
        [18.103159686, 0.0, 3.312625466],
        [26.214427078, 0.0, 9.861137585],
        [30.683994298, 0.0, 19.999488379],
        [30.894756815, 0.0, 26.669409171],
        [31.0, 0.0, 30.0],
    ],
];
const HULL_KNOTS_U: [f64; 16] = [
    0.0,
    0.0,
    0.0,
    0.0,
    0.505209458,
    0.505209458,
    0.628907094,
    0.628907094,
    0.752604729,
    0.752604729,
    0.876302365,
    0.876302365,
    1.0,
    1.0,
    1.0,
    1.0,
];
const HULL_KNOTS_V: [f64; 10] = [0.0, 0.0, 0.0, 0.0, 0.338855265, 0.669860758, 1.0, 1.0, 1.0, 1.0];
#[doc = " The deck well's wall, starboard half: the reference's inner hull net, row i along the length"]
#[doc = " (stern to bow), column j up the wall (all weights 1)."]
const WELL: [[[f64; 3]; 8]; 16] = [
    [
        [-26.100535858, 8.707990184, 8.866753198],
        [-26.290721092, 8.948104771, 9.470774744],
        [-26.45856228, 9.168336103, 10.071268365],
        [-27.32015359, 10.376361996, 13.724904434],
        [-27.327736976, 10.852875617, 16.916216865],
        [-27.342248309, 11.457758843, 22.379313264],
        [-27.350068649, 11.648014589, 24.542826681],
        [-27.3590956, 11.821675912, 26.715948091],
    ],
    [
        [-17.938725337, 9.586420888, 8.901296397],
        [-18.081154417, 9.842135793, 9.497802438],
        [-18.19348215, 10.073579934, 10.09053346],
        [-18.657078114, 11.321536368, 13.678133999],
        [-18.087062534, 11.725664728, 16.83624653],
        [-17.641756192, 12.128663128, 22.291055513],
        [-17.596866163, 12.220771731, 24.449057683],
        [-17.597478678, 12.288908335, 26.619849248],
    ],
    [
        [-10.110770791, 10.425727304, 8.939821738],
        [-10.269150468, 10.691742222, 9.52966156],
        [-10.377952932, 10.929964057, 10.113430779],
        [-10.672462504, 12.200354528, 13.632966946],
        [-9.330943718, 12.559249234, 16.7540192],
        [-8.266286047, 12.783004974, 22.203963428],
        [-8.146314649, 12.781925831, 24.357412703],
        [-8.130160313, 12.748826156, 26.524980465],
    ],
    [
        [-1.254301563, 11.38692194, 8.964840531],
        [-1.260664119, 11.67646964, 9.548312651],
        [-1.229025214, 11.931936616, 10.125952193],
        [-0.749428376, 13.269529788, 13.586959469],
        [0.864455952, 13.529176548, 16.67121046],
        [2.131606005, 13.51444964, 22.10881909],
        [2.267911631, 13.407385032, 24.256697167],
        [2.278902581, 13.26163389, 26.42216896],
    ],
    [
        [-0.990230157, 11.413570424, 8.96639184],
        [-0.991747119, 11.704157099, 9.550547738],
        [-0.955753813, 11.960591526, 10.128847019],
        [-0.452425275, 13.301459598, 13.596111143],
        [1.170064789, 13.555211395, 16.680625503],
        [2.444026945, 13.533634447, 22.10920216],
        [2.581518383, 13.423399985, 24.254866184],
        [2.593058533, 13.274512514, 26.419198378],
    ],
    [
        [-0.443747301, 11.459072244, 8.969375779],
        [-0.435075104, 11.751476985, 9.554378158],
        [-0.389884355, 12.009497288, 10.133494677],
        [0.163278653, 13.355638199, 13.608487523],
        [1.801623388, 13.598399375, 16.692671393],
        [3.087757231, 13.562372554, 22.108250595],
        [3.226949202, 13.445869501, 24.250701437],
        [3.238971498, 13.290699786, 26.413393126],
    ],
    [
        [0.513000393, 11.51353528, 8.975484754],
        [0.540372757, 11.80890883, 9.562167949],
        [0.602337286, 12.069500878, 10.142934899],
        [1.245370397, 13.423506779, 13.633311237],
        [2.908034528, 13.644908193, 16.717279011],
        [4.212614234, 13.583523178, 22.108143816],
        [4.354329709, 13.456706493, 24.244545891],
        [4.366965622, 13.29138093, 26.40414934],
    ],
    [
        [2.459142497, 11.523362875, 8.990401331],
        [2.52740409, 11.823094605, 9.580074269],
        [2.62581954, 12.087207004, 10.163754135],
        [3.460730099, 13.448711978, 13.681457687],
        [5.15889911, 13.623391354, 16.764241051],
        [6.489020712, 13.510686908, 22.109525233],
        [6.633309964, 13.365607047, 24.234952949],
        [6.64547599, 13.182789969, 26.388933546],
    ],
    [
        [4.151143423, 11.354232782, 9.00816666],
        [4.259321212, 11.654105836, 9.600169205],
        [4.392897382, 11.917811778, 10.186345413],
        [5.408256263, 13.26868934, 13.725874028],
        [7.116278978, 13.39895373, 16.807416101],
        [8.451611993, 13.244951609, 22.115559179],
        [8.595294478, 13.088975654, 24.232258328],
        [8.605491696, 12.896527889, 26.381828283],
    ],
    [
        [7.526387883, 10.763788011, 9.048818093],
        [7.71856747, 11.056467525, 9.645314941],
        [7.925753222, 11.31274127, 10.236192379],
        [9.314563675, 12.610755027, 13.817578432],
        [11.019005578, 12.656781633, 16.89647637],
        [12.348276206, 12.432085286, 22.134503741],
        [12.489321237, 12.261544497, 24.235060996],
        [12.49567131, 12.057696994, 26.376346674],
    ],
    [
        [9.771108655, 10.029377312, 9.082535972],
        [10.025611889, 10.306785348, 9.681191632],
        [10.286792142, 10.548764209, 10.274682738],
        [11.944170696, 11.766778755, 13.876266301],
        [13.613217464, 11.765427258, 16.954034717],
        [14.913767607, 11.510826431, 22.155178007],
        [15.050585014, 11.340595113, 24.246931672],
        [15.053984759, 11.139823281, 26.383885651],
    ],
    [
        [13.970044392, 7.911989589, 9.161515214],
        [14.343651073, 8.135815643, 9.764018778],
        [14.707550315, 8.329602074, 10.361537551],
        [16.871399044, 9.293145719, 13.995827832],
        [18.450238816, 9.233044143, 17.069539806],
        [19.69522073, 8.96691352, 22.215016482],
        [19.833607445, 8.814536671, 24.293054272],
        [19.844430349, 8.638636699, 26.423005578],
    ],
    [
        [15.933777562, 6.521361375, 9.204125544],
        [16.364845107, 6.706345078, 9.807646222],
        [16.777920396, 6.865715407, 10.406588376],
        [19.182262283, 7.65247743, 14.048801862],
        [20.705321918, 7.58388925, 17.121195243],
        [21.921109494, 7.338499429, 22.252687454],
        [22.064496513, 7.204352764, 24.326318499],
        [22.085020584, 7.05054929, 26.454200179],
    ],
    [
        [19.040097791, 3.528770172, 9.285509365],
        [19.558405902, 3.630001305, 9.890583366],
        [20.04617874, 3.715719485, 10.4911574],
        [22.812170758, 4.126293506, 14.141792716],
        [24.251122752, 4.060799067, 17.207654043],
        [25.45559901, 3.879908751, 22.333904576],
        [25.62639799, 3.786832399, 24.404584832],
        [25.685937964, 3.681978071, 26.530990679],
    ],
    [
        [20.271462803, 2.002115039, 9.320910494],
        [20.82311514, 2.060382703, 9.926202422],
        [21.339293051, 2.108466488, 10.527289974],
        [24.242214265, 2.328058215, 14.17765804],
        [25.649431756, 2.272513429, 17.240739469],
        [26.863208646, 2.132367267, 22.374275844],
        [27.052896965, 2.061491948, 24.445829703],
        [27.137478098, 1.982248119, 26.572747962],
    ],
    [
        [21.292065959, 0.367965398, 9.355454906],
        [21.869482327, 0.382796551, 9.960954547],
        [22.407790718, 0.392809424, 10.562150966],
        [25.414897454, 0.418470952, 14.211079723],
        [26.799498194, 0.368359442, 17.269059467],
        [28.043224474, 0.265898702, 22.416850272],
        [28.259781224, 0.216645721, 24.491528091],
        [28.378494848, 0.162718959, 26.620056249],
    ],
];
const WELL_KNOTS_U: [f64; 20] = [
    0.040602828,
    0.040602828,
    0.040602828,
    0.040602828,
    0.505209458,
    0.505209458,
    0.51294056,
    0.520671662,
    0.536133867,
    0.567058276,
    0.628907094,
    0.628907094,
    0.752604729,
    0.752604729,
    0.876302365,
    0.876302365,
    0.977861294,
    0.977861294,
    0.977861294,
    0.977861294,
];
const WELL_KNOTS_V: [f64; 12] = [
    0.274351841,
    0.274351841,
    0.274351841,
    0.274351841,
    0.338855265,
    0.338855265,
    0.669860758,
    0.669860758,
    0.886231309,
    0.886231309,
    0.886231309,
    0.886231309,
];
#[doc = " The bicubic surface on `rows` × `cols` poles from `net`, over the knots given."]
fn bicubic(
    rows: usize,
    cols: usize,
    knots_u: &[f64],
    knots_v: &[f64],
    net: impl Fn(usize, usize) -> [f64; 3],
) -> Result<NurbsSurface, Refusal> {
    let poles: Vec<Vec<Vec4>> = (0..rows)
        .map(|i| {
            (0..cols)
                .map(|j| {
                    let [x, y, z] = net(i, j);
                    Vec4::from_point(Vec3::new(x, y, z), 1.0)
                })
                .collect()
        })
        .collect();
    Ok(NurbsSurface::new(3, 3, knots_u.to_vec(), knots_v.to_vec(), poles)?)
}
#[doc = " The deck well: the body inside the inner hull surface and its mirror image."]
fn inner_stern_limit() -> Result<BrepSolid, String> {
    let mut profile = NurbsCurve::new(
        3,
        vec![
            0.292540530324,
            0.292540530324,
            0.292540530324,
            0.292540530324,
            0.33885526461,
            0.33885526461,
            0.342134843652,
            0.342134843652,
            0.342134843652,
            0.342134843652,
        ],
        vec![
            [-26.70258992952, -20.0, 9.206513678876, 1.0],
            [-26.83408351714, -20.0, 9.63482338652, 1.0],
            [-26.95363770071, -20.0, 10.0611412883, 1.0],
            [-27.06733654718, -20.0, 10.515530330814, 1.0],
            [-27.07479441425, -20.0, 10.545592715886, 1.0],
            [-27.08219182292, -20.0, 10.575669545068, 1.0],
        ]
        .into_iter()
        .map(|p| Vec4 { x: p[0], y: p[1], z: p[2], w: p[3] })
        .collect(),
    )?;
    profile = profile.extend_natural(false, 0.05).map_err(|e| e.to_string())?;
    let dom = profile.domain()?;
    let low = profile.evaluate(dom[0])?;
    let top = profile.evaluate(dom[1])?;
    let centre = Vec3::new(-25.746626656513858, -20.0, 9.500000000012);
    let deck = Vec3::new(centre.x, -20.0, 8.5);
    let right = Vec3::new(40.0, -20.0, 8.5);
    let right_top = Vec3::new(40.0, -20.0, 60.0);
    let clearance = Vec3::new(top.x, -20.0, 60.0);
    let arc = make_arc(
        centre,
        Vec3::new(1.0, 0.0, 0.0),
        Vec3::new(0.0, 0.0, 1.0),
        1.0,
        (low.z - centre.z).atan2(low.x - centre.x),
        -std::f64::consts::FRAC_PI_2,
    )?
    .reversed()?;
    Ok(extrude_profile_brep(
        &[
            make_line(right, deck)?,
            arc,
            profile,
            make_line(top, clearance)?,
            make_line(clearance, right_top)?,
            make_line(right_top, right)?,
        ],
        Vec3::new(0.0, 1.0, 0.0),
        40.0,
    )?)
}
pub fn well() -> Result<BrepSolid, Refusal> {
    fn half(sign: f64) -> Result<BrepSolid, String> {
        let side = bicubic(16, 8, &WELL_KNOTS_U, &WELL_KNOTS_V, |i, j| {
            let [x, y, z] = WELL[i][j];
            [x, sign * y, z]
        })?
        .extend_natural(brep_kernel::SurfaceSide::UMin, 0.025)
        .map_err(|e| e.to_string())?
        .extend_natural(brep_kernel::SurfaceSide::UMax, 0.1)
        .map_err(|e| e.to_string())?
        .extend_natural(brep_kernel::SurfaceSide::VMin, 0.05)
        .map_err(|e| e.to_string())?
        .extend_natural(brep_kernel::SurfaceSide::VMax, 0.1)
        .map_err(|e| e.to_string())?;
        let mut back = side.clone();
        for row in &mut back.control_points {
            for p in row {
                p.y = -20.0 * sign * p.w;
            }
        }
        let bridge = |curve: NurbsCurve| -> Result<BrepSolid, String> {
            let rows = curve
                .control_points
                .iter()
                .map(|p| {
                    let mut q = *p;
                    q.y = -20.0 * sign * q.w;
                    vec![*p, q]
                })
                .collect();
            Ok(face_from_surface(&NurbsSurface::new(
                curve.degree,
                1,
                curve.knots.clone(),
                vec![0.0, 0.0, 1.0, 1.0],
                rows,
            )?)?)
        };
        let [u0, u1] = side.domain_u()?;
        let [v0, v1] = side.domain_v()?;
        Ok(solid_from_sheets(
            &[
                face_from_surface(&side)?,
                face_from_surface(&back)?,
                bridge(side.iso_curve_u(u0)?)?,
                bridge(side.iso_curve_u(u1)?)?,
                bridge(side.iso_curve_v(v0)?)?,
                bridge(side.iso_curve_v(v1)?)?,
            ],
            1e-6,
        )?)
    }
    let a = half(1.0)?;
    let b = half(-1.0)?;
    let sharp = boolean_operation_nary(&[a, b, inner_stern_limit()?], BooleanOperation::Intersect)?;
    let mut edges = Vec::new();
    for edge in &sharp.edges {
        let a = edge.curve.evaluate(edge.t0)?;
        let b = edge.curve.evaluate(edge.t1)?;
        let mid = edge.curve.evaluate((edge.t0 + edge.t1) * 0.5)?;
        if mid.x > 20.0 && mid.y.abs() < 1e-6 && a.y.abs() < 1e-6 && b.y.abs() < 1e-6 && (a.z - b.z).abs() > 1.0 {
            edges.push(mid);
        }
    }
    if edges.is_empty() {
        return Err("no inner stem edge".into());
    }
    {
        {
            return Ok(sharp);
        }
    }
}
fn surface(net: impl Fn(usize, usize) -> [f64; 3]) -> Result<NurbsSurface, Refusal> {
    let poles: Vec<Vec<Vec4>> = (0..12)
        .map(|i| {
            (0..6)
                .map(|j| {
                    let [x, y, z] = net(i, j);
                    Vec4::from_point(Vec3::new(x, y, z), 1.0)
                })
                .collect()
        })
        .collect();
    Ok(NurbsSurface::new(3, 3, HULL_KNOTS_U.to_vec(), HULL_KNOTS_V.to_vec(), poles)?)
}
#[doc = " The plane patch through `origin` spanned by `along` and `up`."]
fn plane(origin: Vec3, along: Vec3, up: Vec3) -> Result<NurbsSurface, Refusal> {
    let p = |a: f64, b: f64| Vec4::from_point(origin.add(along.scale(a)).add(up.scale(b)), 1.0);
    Ok(NurbsSurface::new(
        1,
        1,
        vec![0.0, 0.0, 1.0, 1.0],
        vec![0.0, 0.0, 1.0, 1.0],
        vec![vec![p(0.0, 0.0), p(0.0, 1.0)], vec![p(1.0, 0.0), p(1.0, 1.0)]],
    )?)
}
fn reversed(c: &NurbsCurve) -> Result<NurbsCurve, Refusal> {
    Ok(c.reversed()?)
}
#[doc = " The convex cell the planes `n·p = d` bound on the side of `inside`: its corners (where three"]
#[doc = " planes meet within all), each plane's face the corners on it in order round its normal (out)."]
fn cell(planes: &[([f64; 3], f64)], inside: Vec3) -> Result<BrepSolid, Refusal> {
    let unit: Vec<(Vec3, f64)> = planes
        .iter()
        .map(|&(n, d)| {
            let v = Vec3::new(n[0], n[1], n[2]);
            let l = v.length();
            let (v, d) = (v.scale(1.0 / l), d / l);
            if v.dot(inside) - d > 0.0 {
                (v.scale(-1.0), -d)
            } else {
                (v, d)
            }
        })
        .collect();
    let mut points: Vec<Vec3> = Vec::new();
    let mut on: Vec<Vec<usize>> = vec![Vec::new(); unit.len()];
    for a in 0..unit.len() {
        for b in a + 1..unit.len() {
            for c in b + 1..unit.len() {
                let (na, nb, nc) = (unit[a].0, unit[b].0, unit[c].0);
                let det = na.dot(nb.cross(nc));
                if det.abs() < 1e-9 {
                    continue;
                }
                let p = nb
                    .cross(nc)
                    .scale(unit[a].1)
                    .add(nc.cross(na).scale(unit[b].1))
                    .add(na.cross(nb).scale(unit[c].1))
                    .scale(1.0 / det);
                if unit.iter().all(|(n, d)| n.dot(p) - d <= 1e-9) {
                    let k = match points.iter().position(|q| q.sub(p).length() < 1e-9) {
                        Some(k) => k,
                        None => {
                            points.push(p);
                            points.len() - 1
                        }
                    };
                    for f in [a, b, c] {
                        if !on[f].contains(&k) {
                            on[f].push(k);
                        }
                    }
                }
            }
        }
    }
    let mut faces = Vec::new();
    for (f, (n, _)) in unit.iter().enumerate() {
        let ids = &on[f];
        if ids.len() < 3 {
            continue;
        }
        let c = ids.iter().fold(Vec3::new(0.0, 0.0, 0.0), |s, &k| s.add(points[k])).scale(1.0 / ids.len() as f64);
        let u = points[ids[0]].sub(c).scale(1.0 / points[ids[0]].sub(c).length());
        let w = n.cross(u);
        let mut ordered = ids.clone();
        ordered.sort_by(|&a, &b| {
            let (pa, pb) = (points[a].sub(c), points[b].sub(c));
            pa.dot(w).atan2(pa.dot(u)).total_cmp(&pb.dot(w).atan2(pb.dot(u)))
        });
        faces.push(ordered);
    }
    Ok(make_polyhedron_brep(&points, &faces).map_err(|e| e.to_string())?)
}
#[doc = " The cabin: its walls' outer planes and the roof slab (planes of the reference's faces 7522,"]
#[doc = " 8289, 8212, 7540, the deck z = 8.5; the roof 16650 over 13780, 14632, 13788, 14618 and its"]
#[doc = " overhang's underside near z = 35.6), less the room inside (8188, 8588, 7475, 7454, the ceiling"]
#[doc = " 8573)."]
fn cabin() -> Result<(BrepSolid, BrepSolid, BrepSolid), Refusal> {
    let middle = Vec3::new(3.0, 0.0, 20.0);
    let deck = ([0.0, 0.0, 1.0], 8.5);
    let roof_top = ([-0.09584575252026, 0.0, 0.995396198367], 38.797324468046355);
    let outer = cell(
        &[
            deck,
            ([0.999657324976, 0.0, 0.02617694830785], -6.775097214215275),
            ([-0.996917333733, 0.0, 0.07845909572786], -10.29918835737619),
            ([0.05545101143225, 0.998118205779, 0.02617694830789], -7.1524804598613025),
            ([0.05545101143225, -0.998118205779, 0.02617694830789], -7.1524804598613025),
            roof_top,
        ],
        middle,
    )?;
    let roof = cell(
        &[
            ([-0.09584575252026, 0.0, 0.995396198367], 35.797324468046355),
            roof_top,
            ([0.995396198367, 0.0, 0.09584575252026], -5.288448534937341),
            ([-0.995396198367, 0.0, -0.09584575252026], -17.71010407979685),
            ([0.05745137403583, -0.998332979162, 0.005531938123551], -8.896676327317353),
            ([0.05745137403583, 0.998332979162, 0.005531938123551], -8.896676327317353),
        ],
        Vec3::new(3.0, 0.0, 37.5),
    )?;
    let normal = Vec3::new(-0.09584575252026, 0.0, 0.995396198367);
    let mut corners = Vec::new();
    for edge in &roof.edges {
        let p = edge.curve.evaluate(edge.t0)?;
        let q = edge.curve.evaluate(edge.t1)?;
        let delta = q.sub(p);
        if delta.cross(normal).length() < 1e-8 && delta.length() > 2.9 {
            corners.push(p.add(q).scale(0.5));
        }
    }
    if corners.len() != 4 {
        return Err(format!("roof expected four corner edges, got {}", corners.len()));
    }
    let roof = brep_kernel::fillet_edges(&roof, &corners, None, 1.4, false, None)
        .map_err(|e| format!("roof corner rounds: {e}"))?;
    let room = cell(
        &[
            deck,
            ([0.0, 0.0, 1.0], 36.6136507064),
            ([-0.999657324976, 0.0, -0.02617694830785], 4.775097214215193),
            ([-0.996917333733, 0.0, 0.07845909572786], -8.299188357376673),
            ([0.05545101143225, -0.998118205779, 0.02617694830789], -5.152480459862143),
            ([0.05545101143225, 0.998118205779, 0.02617694830789], -5.152480459862143),
        ],
        middle,
    )?;
    Ok((outer, roof, room))
}
#[doc = " The chimney (faces 16848 to 16936, all about the vertical line x = −4, y = 0): radius 3.02 up to"]
#[doc = " 44.72 on a two-degree cone, out to 3.5 through two radius-0.3 rounds,"]
#[doc = " up to 47.7, then a radius-0.3 lip into the top z = 48; and its bore, radius 1.5 down to z = 37."]
fn chimney() -> Result<(BrepSolid, BrepSolid), Refusal> {
    let at = |r: f64, z: f64| Vec3::new(-4.0 + r, 0.0, z);
    let radial = Vec3::new(1.0, 0.0, 0.0);
    let vertical = Vec3::new(0.0, 0.0, 1.0);
    let (r0, z0) = (3.31949250452, 44.71201909779);
    let (r1, z1) = (3.2, 45.3);
    let join_r: f64 = 3.25974625226;
    let join_z: f64 = 45.006009548895;
    let lower = make_arc(
        at(r0, z0),
        radial,
        vertical,
        0.3,
        (join_z - z0).atan2(join_r - r0),
        std::f64::consts::PI - 2.0f64.to_radians(),
    )?
    .reversed()?;
    let upper = make_arc(at(r1, z1), radial, vertical, 0.3, (join_z - z1).atan2(join_r - r1), 0.0)?;
    let lip = make_arc(at(3.2, 47.7), radial, vertical, 0.3, 0.0, std::f64::consts::FRAC_PI_2)?;
    let [lo, _] = lower.domain()?;
    let bottom = at(2.75 + 2.0f64.to_radians().tan(), 38.0);
    let profile = vec![
        make_line(at(0.0, 38.0), bottom)?,
        make_line(bottom, lower.evaluate(lo)?)?,
        lower,
        upper,
        make_line(at(3.5, 45.3), at(3.5, 47.7))?,
        lip,
        make_line(at(3.2, 48.0), at(0.0, 48.0))?,
        make_line(at(0.0, 48.0), at(0.0, 38.0))?,
    ];
    let stack = revolve_profile_brep(&profile, Vec3::new(-4.0, 0.0, 0.0), vertical, std::f64::consts::TAU)?;
    let bore = make_cylinder_brep(Vec3::new(-4.0, 0.0, 37.0), vertical, 1.5, 12.0)?;
    Ok((stack, bore))
}
#[doc = " The hold's coaming (faces 7507 to 12265): |y| ≤ 6 from x = −18 to the cabin, its back corners"]
#[doc = " rounded to 1.28, from the deck up to z = 15.5; and the hold itself (12534 to 13772), x −16 to"]
#[doc = " −8.99, |y| ≤ 4, from z = 6.5 up through it."]
fn hold() -> Result<(BrepSolid, BrepSolid), Refusal> {
    let (r, back, front, half) = (1.285, -17.99837560406, -6.0, 5.998375604067);
    let z = 8.5;
    let p = |x: f64, y: f64| Vec3::new(x, y, z);
    let mut outline = vec![make_line(p(front, -half), p(front, half))?, make_line(p(front, half), p(back + r, half))?];
    outline.push(make_arc(
        p(back + r, half - r),
        Vec3::new(0.0, 1.0, 0.0),
        Vec3::new(-1.0, 0.0, 0.0),
        r,
        0.0,
        std::f64::consts::FRAC_PI_2,
    )?);
    outline.push(make_line(p(back, half - r), p(back, -half + r))?);
    outline.push(make_arc(
        p(back + r, -half + r),
        Vec3::new(-1.0, 0.0, 0.0),
        Vec3::new(0.0, -1.0, 0.0),
        r,
        0.0,
        std::f64::consts::FRAC_PI_2,
    )?);
    outline.push(make_line(p(back + r, -half), p(front, -half))?);
    let upright = extrude_profile_brep(&outline, Vec3::new(0.0, 0.0, 1.0), 15.5 - z)?;
    let angle = 5.0f64.to_radians();
    let (sn, cs) = angle.sin_cos();
    let side_d = 4.775149677103197;
    let back_d = 16.729486054195185;
    let drafted = cell(
        &[
            ([0.0, 0.0, 1.0], z),
            ([0.0, 0.0, 1.0], 15.5),
            ([1.0, 0.0, 0.0], front),
            ([-cs, 0.0, -sn], back_d),
            ([0.0, cs, -sn], side_d),
            ([0.0, -cs, -sn], side_d),
        ],
        Vec3::new(-12.0, 0.0, 10.0),
    )?;
    let zm = 12.0;
    let xm = -(back_d + sn * zm) / cs;
    let ym = (side_d + sn * zm) / cs;
    let drafted =
        brep_kernel::fillet_edges(&drafted, &[Vec3::new(xm, ym, zm), Vec3::new(xm, -ym, zm)], None, r, false, None)
            .map_err(|e| format!("coaming draft corners: {e}"))?;
    let coaming = boolean_operation_nary(&[upright, drafted], BooleanOperation::Intersect)?;
    let hold = cell(
        &[
            ([0.0, 0.0, 1.0], 6.5),
            ([0.0, 0.0, 1.0], 16.0),
            ([1.0, 0.0, 0.0], -15.99783683962),
            ([1.0, 0.0, 0.0], -8.994837046651),
            ([0.0, 1.0, 0.0], 3.997836839629),
            ([0.0, 1.0, 0.0], -3.997836839629),
        ],
        Vec3::new(-12.0, 0.0, 10.0),
    )?;
    Ok((coaming, hold))
}
#[doc = " The cabin's openings: each side's arched door (r 4.55 about (2.17, 27.49), faces 8567/8616)"]
#[doc = " in its frame proud of the wall (r 6 about (2.04, 27.43) out to the plane of 7493/7436); the"]
#[doc = " back wall's round window (r 4.5 about (−7.79, 0, 27.23), 12221) in its bezel (r 6 out to"]
#[doc = " x = −7.95, 8671); the front window (|y| ≤ 5.25, z 24.61 to 34.11, through the front wall)."]
fn tilted_arch(centre: Vec3, inward: Vec3, radius: f64, depth: f64) -> Result<BrepSolid, Refusal> {
    let inward = inward.normalized()?;
    let up = Vec3::new(0.0, 0.0, 1.0).sub(inward.scale(inward.z)).normalized()?;
    let along = up.cross(inward).normalized()?;
    let point = |x: f64, z: f64| centre.add(along.scale(x)).add(up.scale(z));
    let profile = vec![
        make_line(point(-radius, -35.0), point(radius, -35.0))?,
        make_line(point(radius, -35.0), point(radius, 0.0))?,
        make_arc(centre, along, up, radius, 0.0, std::f64::consts::PI)?,
        make_line(point(-radius, 0.0), point(-radius, -35.0))?,
    ];
    Ok(extrude_profile_brep(&profile, inward, depth)?)
}
fn openings() -> Result<(Vec<BrepSolid>, Vec<BrepSolid>), Refusal> {
    let (mut added, mut cut) = (Vec::new(), Vec::new());
    for side in [1.0f64, -1.0] {
        let outward = Vec3::new(-0.05545101143225, 0.998118205779 * side, -0.02617694830789).normalized()?;
        let centre = Vec3::new(2.042772170971, 8.29949186583 * side, 27.433285144133);
        let frame = leaning_frame_arch(centre, outward.scale(-1.0), side, 6.0, 5.0)?;
        let skin = cell(
            &[
                ([-0.05545101143225, 0.998118205779 * side, -0.02617694830789], 7.452480459860072),
                ([0.0, 1.0 * side, 0.0], 6.0),
                ([1.0, 0.0, 0.0], -10.0),
                ([1.0, 0.0, 0.0], 14.0),
                ([0.0, 0.0, 1.0], 8.5),
                ([0.0, 0.0, 1.0], 40.0),
            ],
            Vec3::new(2.0, 7.0 * side, 20.0),
        )?;
        added.push(boolean_operation_nary(&[frame, skin], BooleanOperation::Intersect)?);
        let (d0, d1) = if side > 0.0 { (4.0, 10.0) } else { (-10.0, -4.0) };
        let jambs = cell(
            &[
                ([0.998118416142, 0.05610004451364 * side, 0.02474696677265], -1.3165790171329144),
                ([-0.995376852441, -0.05320150821483 * side, 0.07996574984009], -4.781150401344379),
                ([0.0, 1.0, 0.0], d0),
                ([0.0, 1.0, 0.0], d1),
                ([0.0, 0.0, 1.0], 8.5),
                ([0.0, 0.0, 1.0], 40.0),
            ],
            Vec3::new(2.0, 0.5 * (d0 + d1), 20.0),
        )?;
        cut.push(boolean_operation_nary(
            &[tilted_arch(centre.add(outward.scale(0.5)), outward.scale(-1.0), 4.5, 6.0)?, jambs],
            BooleanOperation::Intersect,
        )?);
    }
    let axis = Vec3::new(0.999657324976, 0.0, 0.02617694830785);
    let axis = axis.scale(1.0 / axis.length());
    let centre = Vec3::new(-7.790651624672, 0.0, 27.233302382696);
    added.push(make_cylinder_brep(centre, axis, 6.0, 0.6)?);
    cut.push(make_cylinder_brep(centre.sub(axis.scale(0.5)), axis, 4.5, 3.5)?);
    let normal = Vec3::new(0.996917333733126, 0.0, -0.07845909572787);
    let vertical = Vec3::new(0.07845909572787, 0.0, 0.996917333733126);
    let horizontal = Vec3::new(0.0, 1.0, 0.0);
    let bottom = Vec3::new(12.490533486586259, 0.0, 23.61410063150852);
    let top = Vec3::new(13.395159604432356, 0.0, 35.10846529454841);
    let height = top.sub(bottom).dot(vertical);
    let at = |y: f64, t: f64| bottom.add(horizontal.scale(y)).add(vertical.scale(t));
    let q = std::f64::consts::FRAC_PI_2;
    let frame = vec![
        make_line(at(-6.25, -0.5), at(6.25, -0.5))?,
        make_arc(at(6.25, 0.0), horizontal, vertical, 0.5, -q, 0.0)?,
        make_line(at(6.75, 0.0), at(6.75, height))?,
        make_arc(at(6.25, height), horizontal, vertical, 0.5, 0.0, q)?,
        make_line(at(6.25, height + 0.5), at(-6.25, height + 0.5))?,
        make_arc(at(-6.25, height), horizontal, vertical, 0.5, q, 2.0 * q)?,
        make_line(at(-6.75, height), at(-6.75, 0.0))?,
        make_arc(at(-6.25, 0.0), horizontal, vertical, 0.5, 2.0 * q, 3.0 * q)?,
    ];
    added.push(extrude_profile_brep(&frame, normal.scale(-1.0), 0.35)?);
    let yz = |y: f64, z: f64| Vec3::new(8.5, y, z);
    let (low, high) = (24.610933473784, 34.111648144249);
    let uy = Vec3::new(0.0, 1.0, 0.0);
    let uz = Vec3::new(0.0, 0.0, 1.0);
    let h = std::f64::consts::FRAC_PI_2;
    let window = vec![
        make_line(yz(-4.75, low), yz(4.75, low))?,
        make_arc(yz(4.75, low + 0.5), uy, uz, 0.5, -h, 0.0)?,
        make_line(yz(5.25, low + 0.5), yz(5.25, high - 0.5))?,
        make_arc(yz(4.75, high - 0.5), uy, uz, 0.5, 0.0, h)?,
        make_line(yz(4.75, high), yz(-4.75, high))?,
        make_arc(yz(-4.75, high - 0.5), uy, uz, 0.5, h, 2.0 * h)?,
        make_line(yz(-5.25, high - 0.5), yz(-5.25, low + 0.5))?,
        make_arc(yz(-4.75, low + 0.5), uy, uz, 0.5, 2.0 * h, 3.0 * h)?,
    ];
    cut.push(extrude_profile_brep(&window, Vec3::new(1.0, 0.0, 0.0), 8.0)?);
    Ok((added, cut))
}
#[doc = " Console lower face and top measured from reference planes7463/8598."]
#[doc = " The radius-five wheel has a radius3.5 recess, radius1.25 hub and"]
#[doc = " thickness1.5; its front, recess and back planes stand0.5 and1.5 apart."]
fn console() -> Result<Vec<BrepSolid>, String> {
    let n = Vec3::new(-0.9969173337331253, 0.0, 0.07845909572787993);
    let lower = cell(
        &[
            ([0.0, 0.0, 1.0], 8.5),
            ([0.0, 0.0, 1.0], 20.5),
            ([n.x, n.y, n.z], -5.80689502304432),
            ([n.x, n.y, n.z], -8.299188357376673),
            ([0.05545101143225, 0.998118205779, 0.02617694830789], -5.152480459862143),
            ([0.05545101143225, -0.998118205779, 0.02617694830789], -5.152480459862143),
        ],
        Vec3::new(8.5, 0.0, 14.0),
    )?;
    let axis = n.scale(-1.0);
    let measured = Vec3::new(6.621934062350597, 0.0, 19.688932343923852);
    let front = measured.add(n.scale(-5.056895023043873 - n.dot(measured)));
    let wheel = make_cylinder_brep(front, axis, 5.0, 1.5)?;
    let cut_origin = front.sub(axis.scale(0.1));
    let recess = boolean_operation_nary(
        &[
            make_cylinder_brep(cut_origin, axis, 3.5, 0.6)?,
            make_cylinder_brep(cut_origin.sub(axis.scale(0.1)), axis, 1.25, 0.8)?,
        ],
        BooleanOperation::Subtract,
    )?;
    let wheel = boolean_operation_nary(&[wheel, recess], BooleanOperation::Subtract)?;
    Ok(vec![lower, wheel])
}
pub fn build() -> Result<BrepSolid, Refusal> {
    let starboard = surface(|i, j| HULL[i][j])?;
    let port = surface(|i, j| {
        let [x, y, z] = HULL[i][j];
        [x, -y, z]
    })?;
    let (s_keel, s_top, s_stern) =
        (starboard.iso_curve_v(0.0)?, starboard.iso_curve_v(1.0)?, starboard.iso_curve_u(0.0)?);
    let (p_keel, p_top, p_stern) = (port.iso_curve_v(0.0)?, port.iso_curve_v(1.0)?, port.iso_curve_u(0.0)?);
    let at = |i: usize, j: usize, side: f64| {
        let [x, y, z] = HULL[i][j];
        Vec3::new(x, side * y, z)
    };
    let line = |a: Vec3, b: Vec3| -> Result<NurbsCurve, Refusal> { Ok(make_line(a, b)?) };
    let stern = NurbsSurface::new(
        3,
        1,
        HULL_KNOTS_V.to_vec(),
        vec![0.0, 0.0, 1.0, 1.0],
        (0..6)
            .map(|j| {
                let [x, _, z] = HULL[0][j];
                vec![Vec4::from_point(Vec3::new(x, -16.8, z), 1.0), Vec4::from_point(Vec3::new(x, 16.8, z), 1.0)]
            })
            .collect(),
    )?;
    let transom = face_from_surface_trimmed(
        &stern,
        &[vec![
            s_stern.clone(),
            line(at(0, 5, 1.0), at(0, 5, -1.0))?,
            reversed(&p_stern)?,
            line(at(0, 0, -1.0), at(0, 0, 1.0))?,
        ]],
    )?;
    let keel = face_from_surface_trimmed(
        &plane(Vec3::new(-26.0, -9.0, 0.0), Vec3::new(42.0, 0.0, 0.0), Vec3::new(0.0, 18.0, 0.0))?,
        &[vec![s_keel.clone(), reversed(&p_keel)?, line(at(0, 0, -1.0), at(0, 0, 1.0))?]],
    )?;
    let top = face_from_surface_trimmed(
        &plane(Vec3::new(-31.0, -16.0, 30.0), Vec3::new(63.0, 0.0, 0.0), Vec3::new(0.0, 32.0, 0.0))?,
        &[vec![s_top.clone(), reversed(&p_top)?, line(at(0, 5, -1.0), at(0, 5, 1.0))?]],
    )?;
    let sheets = vec![face_from_surface(&starboard)?, face_from_surface(&port)?, transom, keel, top];
    let hull = solid_from_sheets(&sheets, 1e-6)?;
    let mut hull_corners = Vec::new();
    for edge in &hull.edges {
        let a = edge.curve.evaluate(edge.t0)?;
        let b = edge.curve.evaluate(edge.t1)?;
        if (a.z - b.z).abs() > 25.0 {
            hull_corners.push(edge.curve.evaluate((edge.t0 + edge.t1) * 0.5)?);
        }
    }
    if hull_corners.len() != 3 {
        return Err(format!("hull expected three corners, got {}", hull_corners.len()));
    }
    let hull = brep_kernel::fillet_edges(&hull, &hull_corners, None, 2.0, false, None)
        .map_err(|e| format!("hull corner rounds: {e}"))?;
    let dp = |x: f64, z: f64| Vec3::new(x, -20.0, z);
    let ramp_normal = Vec3::new(-0.8167244002192078, 0.0, 0.5770279491381468);
    let forward_normal = Vec3::new(-0.2872068857610172, 0.0, 0.9578685738510571);
    let low = dp(5.482111651436, 9.5);
    let high = dp(10.856747283248, 13.641213725189);
    let ramp_start = low.sub(ramp_normal);
    let ramp_end = high.add(ramp_normal);
    let forward_start = high.add(forward_normal);
    let forward_d = forward_normal.dot(Vec3::new(27.921970854318023, 0.0, 19.802027304172213));
    let forward = |x: f64| (forward_d - forward_normal.x * x) / forward_normal.z;
    let radial = Vec3::new(1.0, 0.0, 0.0);
    let vertical = Vec3::new(0.0, 0.0, 1.0);
    let section = vec![
        make_line(dp(-40.0, 8.5), dp(low.x, 8.5))?,
        make_arc(low, radial, vertical, 1.0, -std::f64::consts::FRAC_PI_2, (-ramp_normal.z).atan2(-ramp_normal.x))?,
        make_line(ramp_start, ramp_end)?,
        make_arc(
            high,
            radial,
            vertical,
            1.0,
            forward_normal.z.atan2(forward_normal.x),
            ramp_normal.z.atan2(ramp_normal.x),
        )?
        .reversed()?,
        make_line(forward_start, dp(40.0, forward(40.0)))?,
        make_line(dp(40.0, forward(40.0)), dp(40.0, 60.0))?,
        make_line(dp(40.0, 60.0), dp(-40.0, 60.0))?,
        make_line(dp(-40.0, 60.0), dp(-40.0, 8.5))?,
    ];
    let above = extrude_profile_brep(&section, Vec3::new(0.0, 1.0, 0.0), 40.0)?;
    let open = boolean_operation_nary(&[well()?, above], BooleanOperation::Intersect)?;
    let mut deck_edges = Vec::new();
    for edge in &open.edges {
        let mid = edge.curve.evaluate((edge.t0 + edge.t1) * 0.5)?;
        let floor = (mid.z - 8.5).abs() < 1e-7;
        let bow_deck = (forward_normal.dot(mid) - forward_d).abs() < 1e-7;
        if !(floor || bow_deck) {
            continue;
        }
        let sides: Vec<_> = open
            .shells
            .iter()
            .flat_map(|s| &s.faces)
            .filter(|f| f.loops.iter().flat_map(|l| &l.coedges).any(|c| c.edge_id == edge.id))
            .collect();
        if sides
            .iter()
            .any(|f| f.surface.degree_u == 3 && (f.surface.degree_v == 3 || (bow_deck && f.surface.degree_v == 2)))
            && sides.iter().any(|f| {
                f.surface.control_points.iter().flatten().all(|p| {
                    if floor {
                        (p.z / p.w - 8.5).abs() < 1e-7
                    } else {
                        (forward_normal.dot(Vec3::new(p.x / p.w, p.y / p.w, p.z / p.w)) - forward_d).abs() < 1e-7
                    }
                })
            })
        {
            deck_edges.push(mid);
        }
    }
    {
        {
            deck_edges.clear();
            for edge in &open.edges {
                let mid = edge.curve.evaluate((edge.t0 + edge.t1) * 0.5)?;
                let sides: Vec<_> = open
                    .shells
                    .iter()
                    .flat_map(|s| &s.faces)
                    .filter(|f| f.loops.iter().flat_map(|l| &l.coedges).any(|c| c.edge_id == edge.id))
                    .collect();
                let wall = |f: &&brep_kernel::FaceRecord| f.surface.degree_u == 3 && f.surface.degree_v >= 2;
                let walls = sides.iter().filter(|f| wall(f)).count();
                if walls == 1 && mid.z > 8.4 && mid.z < 18.0 && mid.x < 27.0 && mid.x > -20.0 {
                    deck_edges.push(mid);
                }
            }
        }
    }
    if deck_edges.len() < 4 {
        return Err(format!("well tool expected four side edges, got {}", deck_edges.len()));
    }
    let open = brep_kernel::fillet_edges(&open, &deck_edges, None, 1.0, false, None)
        .map_err(|e| format!("well tool side rounds: {e}"))?;
    {}
    let open = { open };
    let tool_cap = cell(
        &[
            ([-0.35, 0.0, 1.0], 21.0),
            ([1.0, 0.0, 0.0], -50.0),
            ([1.0, 0.0, 0.0], 50.0),
            ([0.0, 1.0, 0.0], -30.0),
            ([0.0, 1.0, 0.0], 30.0),
            ([0.0, 0.0, 1.0], -10.0),
        ],
        Vec3::new(0.0, 0.0, 10.0),
    )?;
    let open = boolean_operation_nary(&[open, tool_cap], BooleanOperation::Intersect)?;
    let mut stern_corners = Vec::new();
    for edge in &open.edges {
        let a = edge.curve.evaluate(edge.t0)?;
        let b = edge.curve.evaluate(edge.t1)?;
        let mid = edge.curve.evaluate((edge.t0 + edge.t1) * 0.5)?;
        if mid.x >= -20.0 || mid.y.abs() < 3.0 || (a.z - b.z).abs() < 1e-5 || (mid.z > 12.0 && (a.z - b.z).abs() < 1.0)
        {
            continue;
        }
        let sides: Vec<_> = open
            .shells
            .iter()
            .flat_map(|s| &s.faces)
            .filter(|f| f.loops.iter().flat_map(|l| &l.coedges).any(|c| c.edge_id == edge.id))
            .collect();
        if sides.len() != 2 {
            continue;
        }
        let normal = |f: &brep_kernel::FaceRecord| -> Result<Vec3, String> {
            let q = brep_kernel::project_point_to_surface(&f.surface, mid)?;
            f.surface.normal(q.u, q.v)
        };
        let dot = normal(sides[0])?.dot(normal(sides[1])?).abs();
        if dot > 0.999999 {
            continue;
        }
        stern_corners.push(mid);
    }
    let open = open;
    let mut open = open;
    for (i, bridge) in hawse_bridge::tools()?.into_iter().enumerate() {
        let side = if i == 0 { -1.0 } else { 1.0 };
        let axis = Vec3::new(0.7071067811866493, 0.6984011233336535 * side, -0.11061587104094556);
        let centre = Vec3::new(24.198656672801327, 4.574626653109219 * side, 20.86803163687767);
        let bore = make_cylinder_brep(centre.sub(axis.scale(3.0)), axis, 2.0, 6.0)?;
        let tool = boolean_operation_nary(&[bridge, bore], BooleanOperation::Union)?;
        open = boolean_operation_nary(&[open, tool], BooleanOperation::Union)?;
    }
    {}
    let bow = |x: f64| (17.52593293781024 + 0.28720688576101716 * x) / 0.9578685738510573;
    let p = |x: f64, z: f64| Vec3::new(x, -20.0, z);
    let ux = Vec3::new(1.0, 0.0, 0.0);
    let uz = Vec3::new(0.0, 0.0, 1.0);
    let circle = |cx: f64, cz: f64, r: f64, a: (f64, f64), b: (f64, f64)| -> Result<NurbsCurve, String> {
        let aa = (a.1 - cz).atan2(a.0 - cx);
        let bb = (b.1 - cz).atan2(b.0 - cx);
        if bb > aa {
            make_arc(p(cx, cz), ux, uz, r, aa, bb)
        } else {
            make_arc(p(cx, cz), ux, uz, r, bb, aa)?.reversed()
        }
    };
    let aft_z = 113.72480466156 - (103.08213815102f64.powi(2) - (-31.0 + 23.0812226811f64).powi(2)).sqrt();
    let aft =
        circle(-23.0812226811, 113.72480466156, 103.08213815102, (-31.0, aft_z), (4.160209751603, 14.307343595602))?;
    let lower = circle(
        3.631671385571,
        16.236241518156,
        2.0,
        (4.160209751603, 14.307343595602),
        (5.265120186009, 15.082185619879),
    )?;
    let upper = circle(
        10.797214604128387,
        19.446266249520868,
        2.0,
        (9.163765803691, 20.600322147795),
        (10.222800832607, 21.362003397221),
    )?;
    let [_, a1] = lower.domain()?;
    let [b0, b1] = upper.domain()?;
    let profile = vec![
        aft,
        lower.clone(),
        make_line(lower.evaluate(a1)?, upper.evaluate(b0)?)?,
        upper.clone(),
        make_line(upper.evaluate(b1)?, p(32.0, bow(32.0)))?,
        make_line(p(32.0, bow(32.0)), p(32.0, 60.0))?,
        make_line(p(32.0, 60.0), p(-31.0, 60.0))?,
        make_line(p(-31.0, 60.0), p(-31.0, aft_z))?,
    ];
    let n = Vec3::new(-0.8167244002192078, 0.0, 0.5770279491381468);
    let nb = Vec3::new(-0.28720688576101716, 0.0, 0.9578685738510573);
    let centre = p(-23.0812226811, 113.72480466156);
    let radius: f64 = 103.08213815102 + 1.7;
    let gap = n.dot(centre) - (2.7026905107585595 + 3.0);
    let foot = centre.sub(n.scale(gap));
    let fillet = foot.add(Vec3::new(-n.z, 0.0, n.x).scale(((radius - 3.0).powi(2) - gap.powi(2)).sqrt()));
    let join = centre.add(fillet.sub(centre).normalized()?.scale(radius));
    let end = fillet.sub(n.scale(3.0));
    let upper_bottom = p(11.538404141692, 18.415722719741);
    let upper_start = upper_bottom.add(n.scale(1.5));
    let upper_end = upper_bottom.add(nb.scale(1.5));
    let left = p(-31.0, 113.72480466156 - (radius.powi(2) - (-31.0 + 23.0812226811f64).powi(2)).sqrt());
    let right = p(32.0, (15.8259329378074 - nb.x * 32.0) / nb.z);
    let underside = vec![
        circle(centre.x, centre.z, radius, (left.x, left.z), (join.x, join.z))?,
        circle(fillet.x, fillet.z, 3.0, (join.x, join.z), (end.x, end.z))?,
        make_line(end, upper_start)?,
        circle(upper_bottom.x, upper_bottom.z, 1.5, (upper_start.x, upper_start.z), (upper_end.x, upper_end.z))?,
        make_line(upper_end, right)?,
        make_line(right, p(32.0, 60.0))?,
        make_line(p(32.0, 60.0), p(-31.0, 60.0))?,
        make_line(p(-31.0, 60.0), left)?,
    ];
    let outer_surfaces: Vec<_> = hull.shells.iter().flat_map(|s| &s.faces).map(|f| f.surface.clone()).collect();
    let over = extrude_profile_brep(&underside, Vec3::new(0.0, 1.0, 0.0), 40.0)?;
    let hull = boolean_operation_nary(&[hull, over], BooleanOperation::Subtract)?;
    let rail = continuous_rail(true)?;
    let shoulder_fill = {
        let raw_rail = continuous_rail(false)?;
        let hull = boolean_operation_nary(&[hull.clone(), raw_rail], BooleanOperation::Union)?;
        let mut shoulders = Vec::new();
        for edge in &hull.edges {
            let mid = edge.curve.evaluate((edge.t0 + edge.t1) * 0.5)?;
            let projected = Vec3::new(mid.x, -20.0, mid.z);
            if !underside
                .iter()
                .take(5)
                .any(|c| brep_kernel::project_point_to_curve(c, projected).map(|q| q.distance < 1e-6).unwrap_or(false))
            {
                continue;
            }
            let sides: Vec<_> = hull
                .shells
                .iter()
                .flat_map(|s| &s.faces)
                .filter(|f| f.loops.iter().flat_map(|l| &l.coedges).any(|c| c.edge_id == edge.id))
                .collect();
            if sides.len() != 2 {
                continue;
            }
            let from_outer = sides.iter().any(|f| {
                outer_surfaces.iter().any(|s| {
                    s.degree_u == f.surface.degree_u
                        && s.degree_v == f.surface.degree_v
                        && s.knots_u == f.surface.knots_u
                        && s.knots_v == f.surface.knots_v
                        && s.control_points.len() == f.surface.control_points.len()
                        && s.control_points.iter().zip(&f.surface.control_points).all(|(a, b)| {
                            a.len() == b.len()
                                && a.iter().zip(b).all(|(a, b)| a.x == b.x && a.y == b.y && a.z == b.z && a.w == b.w)
                        })
                })
            });
            if !from_outer {
                continue;
            }
            shoulders.push(mid);
        }
        let rounded = brep_kernel::fillet_edges(&hull, &shoulders, None, 0.2, false, None)
            .map_err(|e| format!("hull rail shoulder: {e}"))?;
        let fill = boolean_operation_nary(&[rounded, hull], BooleanOperation::Subtract)?;
        fill
    };
    let hull = boolean_operation_nary(&[hull, rail], BooleanOperation::Union)?;
    let mut parts = vec![hull];
    parts.extend(hawse_bosses()?);
    let hull = boolean_operation_nary(&parts, BooleanOperation::Union)?;
    let well_surfaces: Vec<_> = open.shells.iter().flat_map(|s| &s.faces).map(|f| f.surface.clone()).collect();
    let hull = boolean_operation_nary(&[hull, open], BooleanOperation::Subtract)?;
    let mut inner_rims = Vec::new();
    for edge in &hull.edges {
        let mid = edge.curve.evaluate((edge.t0 + edge.t1) * 0.5)?;
        let projected = Vec3::new(mid.x, -20.0, mid.z);
        if !profile
            .iter()
            .take(5)
            .any(|c| brep_kernel::project_point_to_curve(c, projected).map(|f| f.distance < 1e-6).unwrap_or(false))
        {
            continue;
        }
        let sides: Vec<_> = hull
            .shells
            .iter()
            .flat_map(|s| &s.faces)
            .filter(|f| f.loops.iter().flat_map(|l| &l.coedges).any(|c| c.edge_id == edge.id))
            .collect();
        if sides.len() != 2 {
            continue;
        }
        let from_well = sides.iter().any(|f| {
            well_surfaces.iter().any(|s| {
                s.degree_u == f.surface.degree_u
                    && s.degree_v == f.surface.degree_v
                    && s.knots_u == f.surface.knots_u
                    && s.knots_v == f.surface.knots_v
                    && s.control_points.len() == f.surface.control_points.len()
                    && s.control_points.iter().zip(&f.surface.control_points).all(|(a, b)| {
                        a.len() == b.len()
                            && a.iter().zip(b).all(|(a, b)| a.x == b.x && a.y == b.y && a.z == b.z && a.w == b.w)
                    })
            })
        });
        if !from_well {
            continue;
        }
        let normal = |f: &brep_kernel::FaceRecord| -> Result<Vec3, String> {
            let foot = brep_kernel::project_point_to_surface(&f.surface, mid)?;
            f.surface.normal(foot.u, foot.v)
        };
        let dot = normal(sides[0])?.dot(normal(sides[1])?).abs();
        if dot > 0.999999 {
            continue;
        }
        inner_rims.push(mid);
    }
    let hull = brep_kernel::fillet_edges(&hull, &inner_rims, None, 0.2, false, None)
        .map_err(|e| format!("inner rail round: {e}"))?;
    let hull = vertical_corners_after_rim(hull)?;
    let hull = boolean_operation_nary(&[hull, shoulder_fill], BooleanOperation::Union)?;
    {}
    let (_outer, _roof, room) = cabin()?;
    let cab = super::native_roof::build()?;
    let (stack, bore) = chimney()?;
    let (coaming, hold) = hold()?;
    let (added, cut) = openings()?;
    let mut parts = vec![hull, cab, stack, coaming];
    parts.extend(added);
    let built = boolean_operation_nary(&parts, BooleanOperation::Union)?;
    let mut cuts = vec![built, room, bore, hold];
    cuts.extend(cut);
    let shell = boolean_operation_nary(&cuts, BooleanOperation::Subtract)?;
    let mut fitted = vec![shell];
    fitted.extend(console()?);
    let up = Vec3::new(-0.2804565499669897, 0.0, 0.9598667217799633);
    let top = Vec3::new(-27.13424104042, 0.000000000891735, 12.474835774703);
    let boss = make_cylinder_brep(top, up.scale(-1.0), 1.75, 5.0)?;
    fitted.push(brep_kernel::fillet_edges(&boss, &[top.add(Vec3::new(0.0, 1.75, 0.0))], None, 0.1, false, None)?);
    let fitted = boolean_operation_nary(&fitted, BooleanOperation::Union)?;
    let bore = make_cylinder_brep(Vec3::new(-24.89058864068, 0.000000000891746, 4.795902000464), up, 1.0, 10.0)?;
    let shaft = make_cylinder_brep(Vec3::new(-20.0, 0.0, 1.6), Vec3::new(-1.0, 0.0, 0.0), 1.0, 9.0)?;
    let mut cuts = vec![fitted, bore, shaft];
    cuts.extend(keel_glyphs::cutters()?);
    cuts.extend(wall_glyphs::cutters()?);
    let body = boolean_operation_nary(&cuts, BooleanOperation::Subtract)?;
    let plaque = stern_plaque::build()?;
    let body = boolean_operation_nary(&[body, plaque], BooleanOperation::Union)?;
    stern_base_round(body)
}
#[path = "hawse_profiles.rs"]
mod hawse_profiles;
pub fn hawse_bosses() -> Result<Vec<BrepSolid>, String> {
    let mut result = Vec::new();
    for (i, outline) in hawse_profiles::outlines()?.into_iter().enumerate() {
        let sign = if i == 0 { -1.0 } else { 1.0 };
        let hull = surface(|i, j| {
            let [x, y, z] = HULL[i][j];
            [x, sign * y, z]
        })?;
        let sheet = face_from_surface_trimmed(&hull, &[vec![outline]])?;
        let face = &sheet.shells[0].faces[0];
        let centre = Vec3::new(24.198656672801327, sign * 4.574626653109219, 20.86803163687767);
        let foot = brep_kernel::project_point_to_surface(&face.surface, centre)?;
        let normal = face.surface.normal(foot.u, foot.v)?.scale(if face.same_sense { 1.0 } else { -1.0 });
        let axis = Vec3::new(0.7071067811866493, sign * 0.6984011233336535, -0.11061587104094556);
        let thickness = if normal.dot(axis) > 0.0 { 0.3 } else { -0.3 };
        let boss = brep_kernel::thicken_sheet_faces(&[sheet], thickness, brep_kernel::OffsetCorners::Rounded)
            .map_err(|e| e.to_string())?;
        result.push(boss);
    }
    Ok(result)
}
fn leaning_frame_arch(centre: Vec3, inward: Vec3, side: f64, radius: f64, depth: f64) -> Result<BrepSolid, String> {
    let inward = inward.normalized()?;
    let up = Vec3::new(0.0, 0.0, 1.0).sub(inward.scale(inward.z)).normalized()?;
    let along = up.cross(inward).normalized()?;
    let aft = Vec3::new(0.998118416142, 0.05610004451364 * side, 0.02474696677265).normalized()?;
    let fore = Vec3::new(-0.995376852441, -0.05320150821483 * side, 0.07996574984009).normalized()?;
    let a = centre.sub(aft.scale(radius));
    let b = centre.sub(fore.scale(radius));
    let down = |normal: Vec3| -> Result<Vec3, String> {
        let d = inward.cross(normal).normalized()?;
        Ok(if d.z > 0.0 { d.scale(-1.0) } else { d })
    };
    let low_a = a.add(down(aft)?.scale(50.0));
    let low_b = b.add(down(fore)?.scale(50.0));
    let angle = |p: Vec3| {
        let q = p.sub(centre);
        q.dot(up).atan2(q.dot(along))
    };
    let aa = angle(a);
    let bb = angle(b);
    let delta = (aa - bb).rem_euclid(std::f64::consts::TAU);
    let head = if (bb + delta * 0.5).sin() > 0.0 {
        make_arc(centre, along, up, radius, bb, bb + delta)?
    } else {
        make_arc(centre, along, up, radius, aa, aa + std::f64::consts::TAU - delta)?.reversed()?
    };
    Ok(extrude_profile_brep(
        &[make_line(low_a, low_b)?, make_line(low_b, b)?, head, make_line(a, low_a)?],
        inward,
        depth,
    )?)
}
fn stern_base_round(body: BrepSolid) -> Result<BrepSolid, String> {
    let up = Vec3::new(-0.2804565499669897, 0.0, 0.9598667217799633);
    let top = Vec3::new(-27.13424104042, 0.000000000891735, 12.474835774703);
    let mut picks = Vec::new();
    for edge in &body.edges {
        let mid = edge.curve.evaluate((edge.t0 + edge.t1) * 0.5)?;
        let q = mid.sub(top);
        let h = q.dot(up);
        if (q.sub(up.scale(h)).length() - 1.75).abs() > 1e-6 || h >= -0.2 || h <= -5.1 {
            continue;
        }
        let sides: Vec<_> = body
            .shells
            .iter()
            .flat_map(|s| &s.faces)
            .filter(|f| f.loops.iter().flat_map(|l| &l.coedges).any(|c| c.edge_id == edge.id))
            .collect();
        if sides.len() != 2 {
            continue;
        }
        let normal = |f: &brep_kernel::FaceRecord| -> Result<Vec3, String> {
            let q = brep_kernel::project_point_to_surface(&f.surface, mid)?;
            f.surface.normal(q.u, q.v)
        };
        if normal(sides[0])?.dot(normal(sides[1])?).abs() > 0.999999 {
            continue;
        }
        picks.push(mid);
    }
    brep_kernel::fillet_edges(&body, &picks, None, 0.2, false, None).map_err(|e| format!("stern base round: {e}"))
}
#[path = "hawse_bridge_floor_profiles.rs"]
mod hawse_bridge;
fn vertical_corners_after_rim(body: BrepSolid) -> Result<BrepSolid, String> {
    let mut stern = Vec::new();
    let mut bow = Vec::new();
    for e in &body.edges {
        let a = e.curve.evaluate(e.t0)?;
        let b = e.curve.evaluate(e.t1)?;
        let mid = e.curve.evaluate((e.t0 + e.t1) * 0.5)?;
        let at_stern = mid.x >= -27.6
            && mid.x <= -25.5
            && mid.y.abs() >= 7.5
            && mid.y.abs() <= 9.8
            && mid.z >= 8.49
            && mid.z <= 11.5
            && (a.z - b.z).abs() > 1e-5;
        let at_bow =
            mid.x > 20.0 && a.y.abs() < 1e-5 && b.y.abs() < 1e-5 && mid.y.abs() < 1e-5 && (a.z - b.z).abs() > 1e-5;
        if !at_stern && !at_bow {
            continue;
        }
        let faces: Vec<_> = body
            .shells
            .iter()
            .flat_map(|s| &s.faces)
            .filter(|f| f.loops.iter().flat_map(|l| &l.coedges).any(|c| c.edge_id == e.id))
            .collect();
        if faces.len() != 2 {
            continue;
        }
        let normal = |f: &brep_kernel::FaceRecord| -> Result<Vec3, String> {
            let q = brep_kernel::project_point_to_surface(&f.surface, mid)?;
            f.surface.normal(q.u, q.v)
        };
        if normal(faces[0])?.dot(normal(faces[1])?).abs() > 0.999999 {
            continue;
        }
        if at_stern {
            stern.push(mid);
        } else {
            bow.push(mid);
        }
    }
    let mut picks = stern;
    picks.extend(bow);
    if picks.is_empty() {
        return Err("no post-rim vertical crease picks".into());
    }
    Ok(brep_kernel::fillet_edges(&body, &picks, None, 0.6, false, None)
        .map_err(|e| format!("post-rim vertical corners: {e}"))?)
}
pub fn continuous_rail(rounded: bool) -> Result<BrepSolid, Refusal> {
    let xmin = -29.17649931161;
    let xmax = 34.0;
    let big = Vec3::new(-57.94942370201, -330.6868313859, 0.0);
    let mid = Vec3::new(6.268561066884, 25.512539121029, 0.0);
    let stern = Vec3::new(-27.05649931161, -9.120436814916, 0.0);
    let (rb, rm, rs) = (320.92692986437, 41.01497309429, 2.12);
    let tangent = |a: Vec3, r: f64, b: Vec3| -> Result<Vec3, String> { Ok(a.add(b.sub(a).normalized()?.scale(r))) };
    let join = tangent(big, rb, mid)?;
    let rear = tangent(big, rb, stern)?;
    let front = Vec3::new(xmax, mid.y - (rm * rm - (xmax - mid.x).powi(2)).sqrt(), 0.0);
    let start = Vec3::new(xmin, stern.y, 0.0);
    let arc = |c: Vec3, r: f64, a: Vec3, b: Vec3| -> Result<NurbsCurve, String> {
        let mut aa = (a.y - c.y).atan2(a.x - c.x);
        let mut bb = (b.y - c.y).atan2(b.x - c.x);
        if bb - aa > std::f64::consts::PI {
            aa += std::f64::consts::TAU;
        }
        if aa - bb > std::f64::consts::PI {
            bb += std::f64::consts::TAU;
        }
        let c = Vec3::new(c.x, c.y, 8.0);
        let x = Vec3::new(1.0, 0.0, 0.0);
        let y = Vec3::new(0.0, 1.0, 0.0);
        if bb > aa {
            make_arc(c, x, y, r, aa, bb)
        } else {
            make_arc(c, x, y, r, bb, aa)?.reversed()
        }
    };
    let side = vec![arc(stern, rs, start, rear)?, arc(big, rb, rear, join)?, arc(mid, rm, join, front)?];
    let mirror = |c: &NurbsCurve| -> Result<NurbsCurve, String> {
        let mut c = c.clone();
        for q in &mut c.control_points {
            q.y = -q.y;
        }
        c.reversed()
    };
    let mut profile = side.clone();
    profile.push(make_line(Vec3::new(front.x, front.y, 8.0), Vec3::new(front.x, -front.y, 8.0))?);
    for c in side.iter().rev() {
        profile.push(mirror(c)?);
    }
    profile.push(make_line(Vec3::new(start.x, -start.y, 8.0), Vec3::new(start.x, start.y, 8.0))?);
    let outside = extrude_profile_brep(&profile, Vec3::new(0.0, 0.0, 1.0), 24.0)?;
    let cx = -23.0812226811;
    let cz = 113.72480466156;
    let radius = 103.08213815102;
    let n = Vec3::new(-0.8167244002192078, 0.0, 0.5770279491381468);
    let p = |x: f64, z: f64| Vec3::new(x, -20.0, z);
    let circle = |c: Vec3, r: f64, a: Vec3, b: Vec3| -> Result<NurbsCurve, String> {
        let aa = (a.z - c.z).atan2(a.x - c.x);
        let bb = (b.z - c.z).atan2(b.x - c.x);
        if bb > aa {
            make_arc(c, Vec3::new(1.0, 0.0, 0.0), Vec3::new(0.0, 0.0, 1.0), r, aa, bb)
        } else {
            make_arc(c, Vec3::new(1.0, 0.0, 0.0), Vec3::new(0.0, 0.0, 1.0), r, bb, aa)?.reversed()
        }
    };
    let contour = |d: f64, r: f64, round: f64, centre: Vec3| -> Result<Vec<NurbsCurve>, String> {
        let foot = centre.sub(n.scale(n.dot(centre) - (d + round)));
        let offset = ((r - round).powi(2) - (n.dot(centre) - (d + round)).powi(2)).sqrt();
        let fillet = foot.add(Vec3::new(-n.z, 0.0, n.x).scale(offset));
        let join = centre.add(fillet.sub(centre).normalized()?.scale(r));
        let end = fillet.sub(n.scale(round));
        let left = p(xmin, cz - (r * r - (xmin - cx).powi(2)).sqrt());
        let right = p(xmax, (d - n.x * xmax) / n.z);
        Ok(vec![circle(centre, r, left, join)?, circle(fillet, round, join, end)?, make_line(end, right)?])
    };
    let mut top = contour(4.4026905107586485, radius, 2.0, p(cx, cz))?;
    let mut bottom = contour(2.7026905107585595, radius + 1.7, 3.0, p(cx, cz))?;
    let front = Vec3::new(-0.28720688576101716, 0.0, 0.9578685738510573);
    for (curves, c, r, d) in [
        (&mut top, p(10.797214604128387, 19.446266249520868), 2.0, 17.52593293781024),
        (&mut bottom, p(11.538404141692, 18.415722719741), 1.5, 15.8259329378074),
    ] {
        let last = curves.pop().unwrap();
        let start = last.evaluate(last.domain()?[0])?;
        curves.push(make_line(start, c.add(n.scale(r)))?);
        curves.push(circle(c, r, c.add(n.scale(r)), c.add(front.scale(r)))?);
        curves.push(make_line(c.add(front.scale(r)), p(xmax, (d - front.x * xmax) / front.z))?);
    }
    let endpoint = |c: &NurbsCurve, last: bool| -> Result<Vec3, String> {
        let d = c.domain()?;
        c.evaluate(d[usize::from(last)])
    };
    let mut band = top.clone();
    band.push(make_line(endpoint(top.last().unwrap(), true)?, endpoint(bottom.last().unwrap(), true)?)?);
    for c in bottom.iter().rev() {
        band.push(c.reversed()?);
    }
    band.push(make_line(endpoint(&bottom[0], false)?, endpoint(&top[0], false)?)?);
    let band = extrude_profile_brep(&band, Vec3::new(0.0, 1.0, 0.0), 40.0)?;
    let band = boolean_operation_nary(&[outside, band], BooleanOperation::Intersect)?;
    let mut band = band;
    let aft_space = cell(
        &[
            ([1.0, 0.0, 0.0], -40.0),
            ([1.0, 0.0, 0.0], 6.0),
            ([0.0, 1.0, 0.0], -40.0),
            ([0.0, 1.0, 0.0], 40.0),
            ([0.0, 0.0, 1.0], 0.0),
            ([0.0, 0.0, 1.0], 40.0),
        ],
        Vec3::new(0.0, 0.0, 20.0),
    )?;
    let mut late_port = None;
    for (side, centre) in [
        Vec3::new(0.5250219254374002, 63.32482544083301, 18.245162074951487),
        Vec3::new(-1.604318518721385, -63.00761345551, 17.662476605839352),
    ]
    .into_iter()
    .enumerate()
    {
        let carrier = make_cylinder_brep(centre.sub(front.scale(50.0)), front, 79.2, 100.0)?;
        let support = boolean_operation_nary(&[aft_space.clone(), carrier], BooleanOperation::Union)?;
        if side == 1 {
            late_port = Some(support);
            continue;
        }
        band = boolean_operation_nary(&[band, support], BooleanOperation::Intersect)?;
    }
    let support = bow_profiles::extended_support()?;
    let support = boolean_operation_nary(&[aft_space, support], BooleanOperation::Union)?;
    band = boolean_operation_nary(&[band, support], BooleanOperation::Intersect)?;
    let rim_picks = |body: &BrepSolid, top: bool| -> Result<Vec<Vec3>, String> {
        let mut picks = Vec::new();
        for e in &body.edges {
            let p = e.curve.evaluate(e.t0)?;
            let q = e.curve.evaluate(e.t1)?;
            if (p.x - xmax).abs() < 1e-7 && (q.x - xmax).abs() < 1e-7 {
                continue;
            }
            if (p.x - q.x).abs() < 1e-7 && (p.y - q.y).abs() < 1e-7 {
                continue;
            }
            let mid = e.curve.evaluate((e.t0 + e.t1) * 0.5)?;
            let sides: Vec<_> = body
                .shells
                .iter()
                .flat_map(|s| &s.faces)
                .filter(|f| f.loops.iter().flat_map(|l| &l.coedges).any(|c| c.edge_id == e.id))
                .collect();
            if sides.len() != 2 {
                continue;
            }
            let ns = sides
                .iter()
                .map(|f| {
                    let q = brep_kernel::project_point_to_surface(&f.surface, mid)?;
                    Ok(f.surface.normal(q.u, q.v)?.scale(if f.same_sense { 1.0 } else { -1.0 }))
                })
                .collect::<Result<Vec<Vec3>, String>>()?;
            if ns[0].cross(ns[1]).length() < 1e-6 {
                continue;
            }
            if !ns.iter().any(|n| if top { n.z > 0.4 } else { n.z < -0.4 }) {
                continue;
            }
            if ns.iter().all(|n| n.z.abs() > 0.4) {
                continue;
            }
            picks.push(mid);
        }
        Ok(picks)
    };
    let port = late_port.ok_or("missing port support")?;
    let result = if rounded {
        let picks = rim_picks(&band, true)?;
        let top = brep_kernel::fillet_edges(&band, &picks, None, 0.2, false, None)
            .map_err(|e| format!("before-port upper rims: {e}"))?;
        {}
        let clipped = brep_kernel::boolean_operation(&top, &port, BooleanOperation::Intersect, &Default::default())?;
        let picks = rim_picks(&clipped, false)?;
        brep_kernel::fillet_edges(&clipped, &picks, None, 0.2, false, None)
            .map_err(|e| format!("after-port lower rims: {e}"))?
    } else {
        boolean_operation_nary(&[band, port], BooleanOperation::Intersect)?
    };
    Ok(result)
}
