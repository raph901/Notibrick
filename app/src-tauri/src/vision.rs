//! Voir comme la notice : dessine le modèle sous le même angle que la page, et compare. Sans IA, sans carte graphique.
use crate::pieces::*;
use std::{collections::HashMap, sync::Arc};

pub type F3 = [f32; 3];
fn f3(v: V3) -> F3 { v.map(|x| x as f32) }
pub fn mv(m: &[F3; 3], v: F3) -> F3 { std::array::from_fn(|i| m[i][0] * v[0] + m[i][1] * v[1] + m[i][2] * v[2]) }
pub fn mm(a: &[F3; 3], b: &[F3; 3]) -> [F3; 3] { std::array::from_fn(|i| std::array::from_fn(|j| (0..3).map(|k| a[i][k] * b[k][j]).sum())) }
pub fn tr(m: &[F3; 3]) -> [F3; 3] { std::array::from_fn(|i| std::array::from_fn(|j| m[j][i])) }
pub fn plus(a: F3, b: F3) -> F3 { [a[0] + b[0], a[1] + b[1], a[2] + b[2]] }
pub fn moins(a: F3, b: F3) -> F3 { [a[0] - b[0], a[1] - b[1], a[2] - b[2]] }
pub fn pt(a: F3, b: F3) -> f32 { a[0] * b[0] + a[1] * b[1] + a[2] * b[2] }
pub fn cx(a: F3, b: F3) -> F3 { [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]] }
pub const I3: [F3; 3] = [[1., 0., 0.], [0., 1., 0.], [0., 0., 1.]];

/// Une pièce prête à dessiner et à poser. Unités : tenons, y vers le haut.
pub struct Forme {
    pub nom: String, pub desc: String,
    pub tri: Vec<[F3; 3]>, pub nor: Vec<F3>, pub cote_tenon: Vec<bool>, pub lig: Vec<[F3; 2]>,
    pub min: F3, pub max: F3,
    /// Boîte sans les tenons.
    pub cmin: F3, pub cmax: F3,
    pub tenons: Vec<(F3, F3)>, pub prises: Vec<F3>, pub axes: Vec<(F3, F3)>,
    /// Matière (points tous les 0,1 tenon, éclaircis), pour les chocs.
    pub vox: Vec<F3>,
    grille: (usize, usize, usize, Vec<bool>),
}
impl Forme {
    /// Ce point (repère de la pièce) est-il dans la matière ?
    pub fn dedans(&self, p: F3) -> bool {
        let (nx, ny, nz, g) = &self.grille;
        let k: [i32; 3] = std::array::from_fn(|i| ((p[i] - self.cmin[i]) * 10.).floor() as i32);
        k[0] >= 0 && k[1] >= 0 && k[2] >= 0 && (k[0] as usize) < *nx && (k[1] as usize) < *ny && (k[2] as usize) < *nz && g[(k[1] as usize * nz + k[2] as usize) * nx + k[0] as usize]
    }
}
fn tenon(n: &str) -> bool {
    let n = n.rsplit('/').next().unwrap_or(n);
    matches!(n, "stud.dat" | "stud2.dat" | "stud2a.dat" | "stud2s.dat" | "stud2s2.dat" | "stud6.dat" | "stud6a.dat" | "stud10.dat" | "stud13.dat" | "stud15.dat" | "stud17.dat" | "stud17a.dat" | "stud26.dat" | "studp01.dat" | "studa.dat" | "stud7.dat" | "stud9.dat" | "stud20.dat")
}
fn trou(n: &str) -> bool { let n = n.rsplit('/').next().unwrap_or(n); ["axlehol", "axl5h", "confric", "connect", "connhole", "peghole", "beamhol", "npeghol"].iter().any(|p| n.starts_with(p)) || n == "axle.dat" }

pub struct Formes { pub b: Biblio, c: HashMap<String, Arc<Forme>> }
impl Formes {
    pub fn new(b: Biblio) -> Self { Self { b, c: HashMap::new() } }
    fn marche(&mut self, n: &str, m: &M3, t: V3, prof: u8, corps: &mut Vec<[V3; 3]>, st: &mut Vec<[V3; 3]>, a: &mut Vec<(bool, V3, V3)>) {
        if prof > 20 { return }
        let txt = self.b.texte(n).unwrap_or_default();
        for l in txt.lines() {
            match l.as_bytes().first() {
                Some(b'1') => if let Some(r) = ligne1(l) {
                    let (m2, t2) = (mul(m, &r.m), add(app(m, r.t), t));
                    if tenon(&r.nom) {
                        a.push((true, t2, std::array::from_fn(|i| -m2[i][1])));
                        let g = self.b.geo(&r.nom, 0);
                        st.extend(g.tri.iter().map(|q| q.map(|v| add(app(&m2, v), t2))));
                    } else {
                        if trou(&r.nom) { a.push((false, t2, std::array::from_fn(|i| m2[i][1]))) }
                        self.marche(&r.nom, &m2, t2, prof + 1, corps, st, a)
                    }
                },
                Some(b'3' | b'4') => {
                    let v: Vec<f64> = l.split_whitespace().skip(1).filter_map(|x| x.parse().ok()).collect();
                    let v = if v.len() % 3 == 1 { &v[1..] } else { &v[..] };
                    let p: Vec<V3> = v.chunks_exact(3).map(|c| add(app(m, [c[0], c[1], c[2]]), t)).collect();
                    if p.len() >= 3 { corps.push([p[0], p[1], p[2]]) }
                    if p.len() >= 4 { corps.push([p[0], p[2], p[3]]) }
                }
                _ => {}
            }
        }
    }
    pub fn forme(&mut self, nom: &str) -> Option<Arc<Forme>> {
        let n_ = if nom.ends_with(".dat") { nom.to_lowercase() } else { format!("{}.dat", nom.to_lowercase()) };
        let n_ = self.b.trouver(&n_)?;
        if let Some(f) = self.c.get(&n_) { return Some(f.clone()) }
        let (mut corps, mut st, mut acc) = (vec![], vec![], vec![]);
        self.marche(&n_, &ID, [0.; 3], 0, &mut corps, &mut st, &mut acc);
        if corps.is_empty() { return None }
        let g = self.b.geo(&n_, 0);
        let lig = g.lig.iter().map(|l| l.map(|v| f3(monde(v)))).collect();
        let nb = corps.len();
        let bornes = |l: &[[V3; 3]]| { let (mut a, mut b) = ([f32::MAX; 3], [f32::MIN; 3]); for v in l.iter().flatten() { let v = f3(monde(*v)); for i in 0..3 { a[i] = a[i].min(v[i]); b[i] = b[i].max(v[i]) } } (a, b) };
        let (cmin, cmax) = bornes(&corps);
        let vox = matiere(&corps.iter().map(|q| q.map(|v| f3(monde(v)))).collect::<Vec<_>>(), cmin, cmax);
        corps.extend(st);
        let (min, max) = bornes(&corps);
        let (mut tri, mut nor, mut cote) = (vec![], vec![], vec![]);
        for (i, q) in corps.iter().enumerate() {
            let q = q.map(|v| f3(monde(v)));
            let v = cx(moins(q[1], q[0]), moins(q[2], q[0]));
            let l = pt(v, v).sqrt();
            if l < 1e-7 { continue }
            tri.push(q);
            nor.push(v.map(|x| x / l));
            cote.push(i >= nb);
        }
        let norme = |v: V3| { let v = f3([v[0], -v[1], -v[2]]); let l = pt(v, v).sqrt().max(1e-6); v.map(|x| x / l) };
        let (mut tenons, mut axes): (Vec<(F3, F3)>, Vec<(F3, F3)>) = (vec![], vec![]);
        for (t, p, d) in acc { let x = (f3(monde(p)), norme(d)); let l = if t { &mut tenons } else { &mut axes }; if !l.iter().any(|y| (0..3).all(|i| (y.0[i] - x.0[i]).abs() < 0.03) && pt(y.1, x.1) > 0.9) { l.push(x) } }
        let prises = prises(&vox, cmin, cmax);
        let n: [usize; 3] = std::array::from_fn(|i| ((cmax[i] - cmin[i]) * 10.).ceil() as usize + 1);
        let mut g = vec![false; if vox.is_empty() { 0 } else { n[0] * n[1] * n[2] }];
        for v in &vox { let k: [usize; 3] = std::array::from_fn(|i| ((v[i] - cmin[i]) * 10.).floor().max(0.) as usize); if (0..3).all(|i| k[i] < n[i]) { g[(k[1] * n[2] + k[2]) * n[0] + k[0]] = true } }
        let grille = if g.is_empty() { (0, 0, 0, g) } else { (n[0], n[1], n[2], g) };
        let pas = (vox.len() / 700).max(1);
        let f = Arc::new(Forme { desc: self.b.description(&n_), nom: n_.clone(), tri, nor, cote_tenon: cote, lig, min, max, cmin, cmax, tenons, prises, axes, grille, vox: vox.into_iter().step_by(pas).collect() });
        if self.c.len() > 900 { self.c.clear() }
        self.c.insert(n_, f.clone());
        Some(f)
    }
}
/// Remplit la pièce, colonne par colonne, entre son dessous et son dessus.
fn matiere(t: &[[F3; 3]], a: F3, b: F3) -> Vec<F3> {
    let (w, h) = (((b[0] - a[0]) * 10.).ceil().max(1.) as usize, ((b[2] - a[2]) * 10.).ceil().max(1.) as usize);
    if w * h > 400_000 { return vec![] }
    let passe = |s: f32| { let mut z = vec![f32::MIN; w * h]; for q in t { triangle(&q.map(|v| [(v[0] - a[0]) * 10., (v[2] - a[2]) * 10., s * v[1]]), w, h, |i, d| if d > z[i] { z[i] = d }) } z };
    let (haut, bas) = (passe(1.), passe(-1.));
    let mut o = vec![];
    for j in 0..h { for i in 0..w {
        let (u, v) = (haut[j * w + i], -bas[j * w + i]);
        if u <= -1e9 { continue }
        let (k0, k1) = ((v * 10. + 0.5).floor() as i32, (u * 10. + 0.45).floor() as i32);
        for k in k0..k1 { o.push([a[0] + (i as f32 + 0.5) / 10., (k as f32 + 0.5) / 10., a[2] + (j as f32 + 0.5) / 10.]) }
    } }
    o
}
/// Endroits où un tenon entre par dessous (sens : vers le haut).
fn prises(v: &[F3], a: F3, b: F3) -> Vec<F3> {
    let mut col: HashMap<(i32, i32), f32> = HashMap::new();
    for p in v { let e = col.entry(((p[0] * 10.).floor() as i32, (p[2] * 10.).floor() as i32)).or_insert(f32::MAX); *e = e.min(p[1] - 0.05) }
    let axe = |a: f32, b: f32| { let n = (b - a + 0.05).floor().max(1.) as i32; let m = if (b - a) < 1. { (a + b) / 2. - 0.5 } else { a + ((b - a) - n as f32) / 2. }; (0..n).map(|i| m + 0.5 + i as f32).collect::<Vec<_>>() };
    let mut o = vec![];
    for x in axe(a[0], b[0]) { for z in axe(a[2], b[2]) {
        let mut l: Vec<f32> = vec![];
        for i in -4..4 { for j in -4..4 { if let Some(y) = col.get(&((x * 10.).round() as i32 + i, (z * 10.).round() as i32 + j)) { l.push(*y) } } }
        if l.len() < 22 { continue }
        l.sort_by(f32::total_cmp);
        let bas = l[l.len() / 10];
        o.push([x, a[1] + ((bas - a[1]) / 0.4).round() * 0.4, z]);
    } }
    o
}
/// Parcourt les pixels d'un triangle (x, y, profondeur).
#[inline]
pub fn triangle(p: &[F3; 3], w: usize, h: usize, mut f: impl FnMut(usize, f32)) {
    let [a, b, c] = *p;
    let d = (b[0] - a[0]) * (c[1] - a[1]) - (c[0] - a[0]) * (b[1] - a[1]);
    if d.abs() < 1e-7 { return }
    let mi = |i: usize| a[i].min(b[i]).min(c[i]);
    let ma = |i: usize| a[i].max(b[i]).max(c[i]);
    let (x0, x1) = ((mi(0) - 0.5).ceil().max(0.) as i64, ((ma(0) - 0.5).floor() as i64).min(w as i64 - 1));
    let (y0, y1) = ((mi(1) - 0.5).ceil().max(0.) as i64, ((ma(1) - 0.5).floor() as i64).min(h as i64 - 1));
    for y in y0..=y1 { for x in x0..=x1 {
        let (px, py) = (x as f32 + 0.5, y as f32 + 0.5);
        let u = ((px - a[0]) * (c[1] - a[1]) - (c[0] - a[0]) * (py - a[1])) / d;
        let v = ((b[0] - a[0]) * (py - a[1]) - (px - a[0]) * (b[1] - a[1])) / d;
        if u < -1e-4 || v < -1e-4 || u + v > 1.0001 { continue }
        f(y as usize * w + x as usize, a[2] + u * (b[2] - a[2]) + v * (c[2] - a[2]))
    } }
}

/// L'angle de la page : tour (degrés), hauteur (degrés), modèle retourné ou non, pixels par tenon, place du point (0,0,0).
#[derive(Clone, Copy, Debug, serde::Serialize, serde::Deserialize, PartialEq)]
pub struct Vue { pub tour: f32, pub haut: f32, /// côté du modèle qui regarde en haut : 0 le dessus, 1 le dessous, 2 et 3 ±x, 4 et 5 ±z
    #[serde(default)] pub pose: u8, pub ech: f32, pub x: f32, pub y: f32, /// notice où le côté des tenons est noir
    #[serde(default)] pub noir: bool }
impl Vue {
    /// Lignes : droite, bas, vers l'œil (en pixels par tenon).
    pub fn base(&self) -> [F3; 3] {
        let (a, e) = (self.tour.to_radians(), self.haut.to_radians());
        let r = [a.cos(), 0., -a.sin()];
        let w = [a.sin() * e.cos(), e.sin(), a.cos() * e.cos()];
        let u = cx(w, r);
        let m = [r, u.map(|x| -x), w].map(|l| l.map(|x| x * self.ech));
        mm(&m, &self.tourne())
    }
    /// Comment le modèle est tourné sur la page avant de le regarder.
    pub fn tourne(&self) -> [F3; 3] {
        match self.pose { 1 => [[1., 0., 0.], [0., -1., 0.], [0., 0., -1.]], 2 => [[0., -1., 0.], [1., 0., 0.], [0., 0., 1.]], 3 => [[0., 1., 0.], [-1., 0., 0.], [0., 0., 1.]], 4 => [[1., 0., 0.], [0., 0., 1.], [0., -1., 0.]], 5 => [[1., 0., 0.], [0., 0., -1.], [0., 1., 0.]], _ => I3 }
    }
}
/// Couleurs par défaut des trois faces, d'après la couleur de la pièce.
pub fn faces(c: F3) -> [F3; 3] { [1., 0.95, 0.9].map(|k| c.map(|x| x * k)) }
/// Quelle face voit-on : 0 dessus, 1 droite, 2 gauche, 3 entre deux. `n` : repère écran, `v` : vertical du monde.
fn cote_de(n: F3, v: f32) -> usize { if v.abs() > 0.7 { 0 } else if v.abs() > 0.3 { 3 } else if n[0] > 0. { 1 } else { 2 } }
#[derive(Clone)]
pub struct Posee { pub f: Arc<Forme>, pub m: [F3; 3], pub t: F3, /// couleurs : dessus, face droite, face gauche
    pub c: [F3; 3] }
#[derive(Clone)]
pub struct Image { pub w: usize, pub h: usize, pub c: Vec<F3>, pub z: Vec<f32>, pub id: Vec<i32>, pub face: Vec<u8> }
impl Image {
    pub fn vide(w: usize, h: usize, fond: F3) -> Self { Self { w, h, c: vec![fond; w * h], z: vec![-1e9; w * h], id: vec![-1; w * h], face: vec![9; w * h] } }
}
pub fn dessiner(l: &[Posee], vue: &Vue, fond: F3, w: usize, h: usize) -> Image {
    let mut im = Image::vide(w, h, fond);
    for (k, p) in l.iter().enumerate() { peindre(&mut im, p, k as i32, vue) }
    for (k, p) in l.iter().enumerate() { traits(&mut im, p, k as i32, vue) }
    im
}
fn peindre(im: &mut Image, p: &Posee, k: i32, vue: &Vue) {
    let b = vue.base();
    let bm = mm(&b, &p.m);
    let o = plus(mv(&b, p.t), [vue.x, vue.y, 0.]);
    let (w, h) = (im.w, im.h);
    let haut = vue.tourne()[1];
    for (i, t) in p.f.tri.iter().enumerate() {
        let n = mv(&bm, p.f.nor[i]).map(|x| x / vue.ech);
        // n en repère écran : x droite, y bas, z vers l'œil
        let n = if n[2] < 0. { n.map(|x| -x) } else { n };
        let mt = mv(&p.m, p.f.nor[i]);
        let g = cote_de(n, pt(haut, mt));
        let c = if g == 3 { let k = if n[0] > 0. { 1 } else { 2 }; std::array::from_fn(|i| (p.c[0][i] + p.c[k][i]) / 2.) } else { p.c[g] };
        let g = g as u8;
        let c = if vue.noir && p.f.cote_tenon[i] && p.f.nor[i][1].abs() < 0.5 && lum(p.c[0]) > 45. { [14.; 3] } else { c };
        let g = if p.f.cote_tenon[i] { 9 } else { g };
        let q = t.map(|v| plus(mv(&bm, v), o));
        triangle(&q, w, h, |i, d| if d > im.z[i] { im.z[i] = d; im.c[i] = c; im.id[i] = k; im.face[i] = g });
    }
}
fn lum(c: F3) -> f32 { c[0] * 0.3 + c[1] * 0.6 + c[2] * 0.1 }
fn traits(im: &mut Image, p: &Posee, k: i32, vue: &Vue) {
    let b = vue.base();
    let bm = mm(&b, &p.m);
    let o = plus(mv(&b, p.t), [vue.x, vue.y, 0.]);
    let c = if lum(p.c[0]) < 60. { [if vue.noir { 200. } else { 110. }; 3] } else { [22.; 3] };
    let biais = 0.06 * vue.ech;
    let ep = ((vue.ech * 0.028).round() as i64).max(1);
    // trait plus fin qu'un point : on le mélange
    let fin = (vue.ech * 0.028 * 1.2).min(1.);
    for l in &p.f.lig {
        let q = l.map(|v| plus(mv(&bm, v), o));
        let d = moins(q[1], q[0]);
        let n = d[0].abs().max(d[1].abs()) as usize + 1;
        for i in 0..=n {
            let u = i as f32 / n as f32;
            let (x, y, z) = ((q[0][0] + u * d[0]).floor(), (q[0][1] + u * d[1]).floor(), q[0][2] + u * d[2]);
            for dy in 0..ep { for dx in 0..ep {
                let (x, y) = (x as i64 + dx - ep / 2, y as i64 + dy - ep / 2);
                if x < 0 || y < 0 || x >= im.w as i64 || y >= im.h as i64 { continue }
                let j = y as usize * im.w + x as usize;
                if z + biais > im.z[j] { let v = im.c[j]; im.c[j] = std::array::from_fn(|i| v[i] + (c[i] - v[i]) * fin); im.face[j] = 9; if im.id[j] < 0 { im.id[j] = k; im.z[j] = z } }
            } }
        }
    }
}
/// Rectangle occupé à l'écran (sans décalage).
pub fn cadre(l: &[Posee], vue: &Vue) -> (f32, f32, f32, f32) {
    let b = vue.base();
    let mut r = (f32::MAX, f32::MAX, f32::MIN, f32::MIN);
    for p in l { for i in 0..8 { let v = std::array::from_fn(|k| if i >> k & 1 == 1 { p.f.max[k] } else { p.f.min[k] }); let q = mv(&b, plus(mv(&p.m, v), p.t)); r = (r.0.min(q[0]), r.1.min(q[1]), r.2.max(q[0]), r.3.max(q[1])) } }
    r
}

/// Image de la page, réduite à la zone du modèle.
#[derive(Clone)]
pub struct Page { pub w: usize, pub h: usize, pub c: Vec<F3>, /// 0 = à ignorer (texte, flèches, contour rouge)
    pub p: Vec<f32>, pub fond: F3, /// Ce point n'est pas le fond autour du modèle.
    pub plein: Vec<bool>, /// Coût d'un point que rien ne couvre.
    pub vide: Vec<f32> }
impl Page {
    pub fn new(im: &image::RgbImage, larg: usize) -> (Self, f32) {
        let k = (larg as f32 / im.width().max(im.height()) as f32).min(1.);
        let (w, h) = (((im.width() as f32 * k) as u32).max(8), ((im.height() as f32 * k) as u32).max(8));
        let r = image::imageops::resize(im, w, h, image::imageops::FilterType::Triangle);
        let c: Vec<F3> = r.pixels().map(|p| p.0.map(|x| x as f32)).collect();
        // fond : la couleur la plus fréquente sur le bord
        let mut hi: HashMap<[u8; 3], (u32, F3)> = HashMap::new();
        for y in 0..h { for x in 0..w { if x < 4 || y < 4 || x >= w - 4 || y >= h - 4 { let v = c[(y * w + x) as usize]; let e = hi.entry(v.map(|a| (a / 12.) as u8)).or_insert((0, [0.; 3])); e.0 += 1; e.1 = plus(e.1, v) } } }
        let f = hi.values().max_by_key(|x| x.0).map(|x| x.1.map(|a| a / x.0 as f32)).unwrap_or([255.; 3]);
        // contour rouge ou vert ajouté par la notice : fin, il ne compte presque pas
        let vif: Vec<bool> = c.iter().map(|v| (v[0] > 205. && v[1] < 80. && v[2] < 80.) || (v[1] > 190. && v[0] < 100. && v[2] < 100.)).collect();
        let p = (0..c.len() as i64).map(|i| {
            if !vif[i as usize] { return 1. }
            let (w, h) = (w as i64, h as i64);
            let n = (-4..5).map(|a| (-4..5).filter(|b| { let (x, y) = (i % w + b, i / w + a); x >= 0 && y >= 0 && x < w && y < h && vif[(y * w + x) as usize] }).count()).sum::<usize>();
            if n < 46 { 0.15 } else { 1. }
        }).collect();
        // le fond est ce qui rejoint le bord sans traverser un trait : une pièce de la même couleur n'est pas du fond
        let (w, h) = (w as usize, h as usize);
        let mut plein = vec![true; w * h];
        let mut pile: Vec<usize> = (0..w * h).filter(|i| i % w == 0 || i % w == w - 1 || *i < w || *i >= w * h - w).collect();
        while let Some(i) = pile.pop() {
            if !plein[i] || ecart(c[i], f) > 9. { continue }
            plein[i] = false;
            if i % w > 0 { pile.push(i - 1) }
            if i % w < w - 1 { pile.push(i + 1) }
            if i >= w { pile.push(i - w) }
            if i + w < w * h { pile.push(i + w) }
        }
        let vide = (0..w * h).map(|i| if plein[i] { (ecart(c[i], f) * 2.5).min(55.) } else { 0. }).collect();
        (Self { w, h, c, p, fond: f, plein, vide }, k)
    }
    pub fn plein(&self, i: usize) -> bool { self.plein[i] }
}
pub fn ecart(a: F3, b: F3) -> f32 { ((a[0] - b[0]).abs() + (a[1] - b[1]).abs() + (a[2] - b[2]).abs()) / 3. }
