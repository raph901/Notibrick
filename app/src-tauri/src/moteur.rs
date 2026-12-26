//! Trouve l'angle de la page puis la place des pièces nouvelles, en comparant avec l'image. Tout est calculé ici, sans IA.
use crate::vision::*;
use std::{collections::HashMap, sync::Arc};

pub type R3 = [F3; 3];
/// Ce qu'il faut placer : une pièce, ou un sous-ensemble déjà monté (`l` : ses pièces autour de l'origine).
#[derive(Clone)]
pub struct Neuve { pub l: Vec<Posee>, pub cle: usize, te: Vec<(F3, F3)>, pr: Vec<(F3, F3)>, ax: Vec<(F3, F3)>, vox: Vec<F3>, bas: f32 }
impl Neuve {
    pub fn new(l: Vec<Posee>, cle: usize) -> Self {
        let (te, pr, ax) = accroches(&l);
        // dans un sous-ensemble, les accroches déjà prises ne servent plus
        let seul = l.len() < 2;
        let libre = |a: &(F3, F3), o: &[(F3, F3)]| seul || !o.iter().any(|b| (0..3).all(|i| (a.0[i] - b.0[i]).abs() < 0.05) && pt(a.1, b.1) > 0.9);
        let (te2, pr2) = (te.iter().filter(|a| libre(a, &pr)).copied().collect(), pr.iter().filter(|a| libre(a, &te)).copied().collect());
        let vox: Vec<F3> = l.iter().flat_map(|p| p.f.vox.iter().map(|v| plus(mv(&p.m, *v), p.t))).collect();
        let pas = (vox.len() / 900).max(1);
        let bas = l.iter().map(|p| boite(p).0[1]).fold(f32::MAX, f32::min);
        Self { te: te2, pr: pr2, ax, vox: vox.into_iter().step_by(pas).collect(), l, cle, bas }
    }
    pub fn posee(&self, m: &R3, t: F3) -> Vec<Posee> { self.l.iter().map(|p| Posee { f: p.f.clone(), m: mm(m, &p.m), t: plus(mv(m, p.t), t), c: p.c }).collect() }
}
/// Tenons, prises (dessous) et trous d'axe, avec leur sens.
pub fn accroches(l: &[Posee]) -> (Vec<(F3, F3)>, Vec<(F3, F3)>, Vec<(F3, F3)>) {
    let (mut te, mut pr, mut ax) = (vec![], vec![], vec![]);
    for p in l {
        te.extend(p.f.tenons.iter().map(|(a, d)| (plus(mv(&p.m, *a), p.t), mv(&p.m, *d))));
        pr.extend(p.f.prises.iter().map(|a| (plus(mv(&p.m, *a), p.t), mv(&p.m, [0., 1., 0.]))));
        ax.extend(p.f.axes.iter().map(|(a, d)| (plus(mv(&p.m, *a), p.t), mv(&p.m, *d))));
    }
    (te, pr, ax)
}
#[derive(Clone, Debug)]
pub struct Pose { pub cle: usize, pub m: R3, pub t: F3 }
#[derive(Clone)]
pub struct Solution { pub poses: Vec<Pose>, pub gain: f32, pub vue: Vue, pub err: f32 }

/// Les 24 façons droites de tenir une pièce ; les 4 premières sont debout.
pub fn rots24() -> Vec<R3> {
    let mut o = vec![];
    for p in [[0, 1, 2], [0, 2, 1], [1, 0, 2], [1, 2, 0], [2, 0, 1], [2, 1, 0]] {
        for s in 0..8 {
            let mut m = [[0f32; 3]; 3];
            for i in 0..3 { m[i][p[i]] = if s >> i & 1 == 1 { -1. } else { 1. } }
            if pt(m[0], cx(m[1], m[2])) > 0. { o.push(m) }
        }
    }
    o.sort_by_key(|m| (-(m[1][1] as i32), m[1][1] == 0.));
    o
}
pub fn proche(a: &R3, b: &R3) -> bool { (0..3).all(|i| (0..3).all(|j| (a[i][j] - b[i][j]).abs() < 0.02)) }

fn erreur(a: F3, b: F3) -> f32 { ecart(a, b).min(55.) }
/// Écart moyen entre le dessin et la page. `partiel` : des pièces manquent encore dans le dessin.
pub fn mesurer(l: &[Posee], vue: &Vue, pg: &Page, partiel: bool) -> f32 {
    let im = dessiner(l, vue, pg.fond, pg.w, pg.h);
    let (mut e, mut n) = (0f64, 0f64);
    for i in 0..pg.c.len() {
        let (d, p) = (im.id[i] >= 0, pg.plein(i));
        if !d && !p { continue }
        let k = if d { 1. } else if partiel { 0.9 } else { 1. } * pg.p[i];
        n += pg.p[i] as f64;
        e += (k * if !d { pg.vide[i] } else if !p { 55. } else { erreur(im.c[i], pg.c[i]) }) as f64;
    }
    // pièces coupées par le bord de l'image
    let (w, h) = (pg.w, pg.h);
    let bord = (0..w).flat_map(|x| [x, (h - 1) * w + x]).chain((0..h).flat_map(|y| [y * w, y * w + w - 1])).filter(|i| im.id[*i] >= 0).count();
    ((e + bord as f64 * 55. * 4.) / n.max(1.)) as f32
}
fn reduite(pg: &Page, k: usize) -> Page {
    let (w, h) = (pg.w / k, pg.h / k);
    let (mut c, mut p, mut v, mut f) = (vec![[0.; 3]; w * h], vec![0.; w * h], vec![0.; w * h], vec![0; w * h]);
    for y in 0..h * k { for x in 0..w * k { let (i, j) = (y / k * w + x / k, y * pg.w + x); c[i] = plus(c[i], pg.c[j]); p[i] += pg.p[j]; v[i] += pg.vide[j]; f[i] += pg.plein[j] as usize } }
    let q = 1. / (k * k) as f32;
    let m = |l: Vec<f32>| l.into_iter().map(|x| x * q).collect();
    Page { w, h, c: c.into_iter().map(|v| v.map(|x| x * q)).collect(), p: m(p), fond: pg.fond, plein: f.into_iter().map(|n| n * 2 > k * k).collect(), vide: m(v) }
}
fn echelle(v: &Vue, k: f32) -> Vue { Vue { ech: v.ech * k, x: v.x * k, y: v.y * k, ..*v } }
fn plein_cadre(pg: &Page) -> Option<(f32, f32, f32, f32)> {
    // ignore les poussières : une ligne compte à partir de quelques points
    let (mut cx_, mut cy) = (vec![0; pg.w], vec![0; pg.h]);
    for y in 0..pg.h { for x in 0..pg.w { if pg.plein(y * pg.w + x) && pg.p[y * pg.w + x] > 0.5 { cx_[x] += 1; cy[y] += 1 } } }
    let b = |l: &[i32]| Some((l.iter().position(|x| *x > 1)? as f32, l.iter().rposition(|x| *x > 1)? as f32 + 1.));
    let ((a, c), (b, d)) = (b(&cx_)?, b(&cy)?);
    Some((a, b, c, d))
}
fn descendre(l: &[Posee], mut v: Vue, pg: &Page, partiel: bool, pas: [f32; 5], fin: f32) -> (f32, Vue) {
    let mut e = mesurer(l, &v, pg, partiel);
    let mut p = pas;
    while p[3] > fin {
        let mut mieux = false;
        for i in [3, 4, 2, 0, 1] { for s in [1., -1.] {
            if p[i] == 0. { continue }
            loop {
                let mut u = v;
                match i { 0 => u.tour += s * p[0], 1 => u.haut += s * p[1], 2 => u.ech *= 1. + s * p[2], 3 => u.x += s * p[3], _ => u.y += s * p[4] }
                if u.haut < 12. || u.haut > 80. { break }
                if i == 2 { let c = cadre(l, &v); let k = u.ech / v.ech; u.x -= (c.0 + c.2) / 2. * (k - 1.); u.y -= (c.1 + c.3) / 2. * (k - 1.) }
                let f = mesurer(l, &u, pg, partiel);
                if f < e - 1e-4 { e = f; v = u; mieux = true } else { break }
            }
        } }
        if !mieux { p = p.map(|x| x * 0.5) }
    }
    (e, v)
}
/// Fait le même travail sur chaque élément, avec tous les cœurs.
pub fn paralleles<T: Sync, R: Send>(l: &[T], f: impl Fn(&T) -> R + Sync) -> Vec<R> {
    let n = std::thread::available_parallelism().map_or(2, |n| n.get()).min(l.len()).max(1);
    let i = std::sync::atomic::AtomicUsize::new(0);
    let mut r: Vec<(usize, R)> = std::thread::scope(|s| {
        let h: Vec<_> = (0..n).map(|_| s.spawn(|| { let mut o = vec![]; loop { let k = i.fetch_add(1, std::sync::atomic::Ordering::Relaxed); if k >= l.len() { break o } o.push((k, f(&l[k]))) } })).collect();
        h.into_iter().flat_map(|h| h.join().unwrap_or_default()).collect()
    });
    r.sort_by_key(|x| x.0);
    r.into_iter().map(|x| x.1).collect()
}
/// Cherche l'angle de la page. `essais` : angles à tenter (tour, hauteur, pose) ; `ech` : échelles possibles (pixels par tenon).
pub fn caler(l: &[Posee], pg: &Page, essais: &[(f32, f32, u8)], ech: Option<f32>, partiel: bool, libre: bool, styles: &[bool]) -> Option<(f32, Vue)> {
    if l.is_empty() { return None }
    let k = (pg.w.max(pg.h) as f32 / 130.).ceil().max(1.) as usize;
    let q = reduite(pg, k);
    let f = plein_cadre(&q)?;
    let taches: Vec<(Vue, f32, (f32, f32, f32, f32))> = essais.iter().flat_map(|e| styles.iter().map(move |n| (*e, *n))).flat_map(|((tour, haut, pose), noir)| {
        let v0 = Vue { tour, haut, pose, noir, ech: 1., x: 0., y: 0. };
        let c = cadre(l, &v0);
        let max = ((f.2 - f.0) / (c.2 - c.0)).min((f.3 - f.1) / (c.3 - c.1)) * 1.04;
        let es: Vec<f32> = match ech { Some(e) if e / k as f32 <= max * 1.15 => [0.985, 1., 1.015].map(|r| e / k as f32 * r).to_vec(), _ => (0..if partiel { 28 } else { 4 }).map(|i| max * 0.965f32.powi(i)).collect() };
        es.into_iter().map(move |s| (v0, s, c))
    }).collect();
    let mut o = paralleles(&taches, |(v0, s, c)| {
        // un seul dessin, glissé partout où le modèle tient dans la page
        let (s, dx, dy) = (*s, 1. - (c.0 * *s).floor(), 1. - (c.1 * *s).floor());
        let (w, h) = (((c.2 - c.0) * s) as usize + 4, ((c.3 - c.1) * s) as usize + 4);
        let im = dessiner(l, &Vue { ech: s, x: dx, y: dy, ..*v0 }, [0.; 3], w, h);
        let pts: Vec<(i32, i32, F3)> = (0..w * h).filter(|i| im.id[*i] >= 0).map(|i| ((i % w) as i32, (i / w) as i32, im.c[i])).collect();
        let poids = if partiel { 0.9 } else { 1. };
        let fond: f32 = (0..q.c.len()).filter(|i| q.plein(*i)).map(|i| q.p[i]).sum();
        let tout: f32 = (0..q.c.len()).filter(|i| q.plein(*i)).map(|i| q.p[i] * q.vide[i]).sum();
        let (x0, x1) = ((f.0 as i32).min(f.2 as i32 - w as i32) - 1, (f.0 as i32).max(f.2 as i32 - w as i32) + 2);
        let (y0, y1) = ((f.1 as i32).min(f.3 as i32 - h as i32) - 1, (f.1 as i32).max(f.3 as i32 - h as i32) + 2);
        let mut r = vec![];
        for oy in y0..=y1 { for ox in x0..=x1 {
            let (mut e, mut couvert, mut n) = (0f32, 0f32, fond);
            for (x, y, c) in &pts {
                let (x, y) = (x + ox, y + oy);
                if x < 0 || y < 0 || x >= q.w as i32 || y >= q.h as i32 { e += 55.; n += 1.; continue }
                let i = y as usize * q.w + x as usize;
                if q.plein(i) { e += q.p[i] * erreur(*c, q.c[i]); couvert += q.p[i] * q.vide[i] } else { e += 55. * q.p[i]; n += q.p[i] }
            }
            r.push(((e + (tout - couvert) * poids) / n.max(1.), Vue { ech: s, x: dx + ox as f32, y: dy + oy as f32, ..*v0 }))
        } }
        r.sort_by(|a, b| a.0.total_cmp(&b.0));
        r.truncate(3);
        r
    }).into_iter().flatten().collect::<Vec<_>>();
    // à égalité, le modèle reste dans le même sens que d'habitude
    let note = |x: &(f32, Vue)| x.0 + if x.1.pose != essais[0].2 { 1.5 } else { 0. };
    let trier = |o: &mut Vec<(f32, Vue)>, n: usize| {
        o.sort_by(|a, b| note(a).total_cmp(&note(b)));
        let mut r: Vec<(f32, Vue)> = vec![];
        for x in o.drain(..) { if r.len() >= n { break } if !r.iter().any(|y| (y.1.tour - x.1.tour).abs() < 1. && (y.1.haut - x.1.haut).abs() < 1. && y.1.pose == x.1.pose && y.1.noir == x.1.noir && (y.1.x - x.1.x).abs() < 2.6 && (y.1.y - x.1.y).abs() < 2.6 && (y.1.ech / x.1.ech - 1.).abs() < 0.07) { r.push(x) } }
        r
    };
    let mut r = trier(&mut o, 10);
    let a = if libre { 4. } else { 0. };
    r = paralleles(&r, |x| descendre(l, x.1, &q, partiel, [a, a, 0.02, 0.6, 0.6], 0.2));
    let mut r = trier(&mut r, 3);
    let k2 = (pg.w.max(pg.h) as f32 / 280.).ceil().max(1.) as usize;
    let q2 = reduite(pg, k2);
    r = paralleles(&r, |x| descendre(l, echelle(&x.1, k as f32 / k2 as f32), &q2, partiel, [a / 4., a / 4., 0.008, 0.6, 0.6], 0.12));
    r.sort_by(|a, b| note(a).total_cmp(&note(b)));
    let v = echelle(&r[0].1, k2 as f32);
    Some(descendre(l, v, pg, partiel, [a / 10., a / 10., 0.002, 0.5, 0.5], 0.12))
}

/// Apprend les couleurs de la notice : médiane de ce qu'on voit sur chaque face.
pub fn teintes(l: &[Posee], coul: &[usize], vue: &Vue, pg: &Page) -> HashMap<(usize, usize), F3> {
    let im = dessiner(l, vue, pg.fond, pg.w, pg.h);
    let mut m: HashMap<(usize, usize), Vec<F3>> = HashMap::new();
    for y in 1..pg.h - 1 { for x in 1..pg.w - 1 {
        let i = y * pg.w + x;
        if im.id[i] < 0 || im.face[i] > 2 || [i - 1, i + 1, i - pg.w, i + pg.w].iter().any(|j| im.id[*j] != im.id[i] || im.face[*j] != im.face[i]) { continue }
        m.entry((coul[im.id[i] as usize], im.face[i] as usize)).or_default().push(pg.c[i])
    } }
    m.into_iter().filter(|x| x.1.len() >= 25).map(|(k, v)| (k, std::array::from_fn(|i| { let mut a: Vec<f32> = v.iter().map(|x| x[i]).collect(); a.sort_by(f32::total_cmp); a[a.len() / 2] }))).collect()
}

struct Tampon { w: usize, h: usize, dx: i32, dy: i32, c: Vec<F3>, z: Vec<f32>, oui: Vec<bool>, n: usize }
/// Dessin d'une pièce seule, gardé en mémoire.
fn tampon(n: &Neuve, m: &R3, vue: &Vue) -> Tampon {
    let v = Vue { x: 0., y: 0., ..*vue };
    let l = n.posee(m, [0.; 3]);
    let c = cadre(&l, &v);
    let (dx, dy) = (c.0.floor() as i32 - 2, c.1.floor() as i32 - 2);
    let (w, h) = ((c.2 - dx as f32).ceil() as usize + 3, (c.3 - dy as f32).ceil() as usize + 3);
    let im = dessiner(&l, &Vue { x: -dx as f32, y: -dy as f32, ..v }, [0.; 3], w, h);
    let oui: Vec<bool> = im.id.iter().map(|x| *x >= 0).collect();
    Tampon { w, h, dx, dy, n: oui.iter().filter(|x| **x).count(), c: im.c, z: im.z, oui }
}
#[derive(Clone)]
struct Etat { l: Vec<Posee>, poses: Vec<Pose>, reste: Vec<usize>, c: Vec<F3>, z: Vec<f32>, e: Vec<f32>, gain: f32, incert: f32 }

/// Note, rotation, place, gain, taille, décalage de la flèche.
type Piste = (f32, usize, F3, f32, f32, F3);
pub struct Solveur<'a> { pub fleches: bool, debut: std::time::Instant, pub pg: &'a Page, pub vue: Vue, rots: Vec<R3>, cache: HashMap<(usize, usize), Arc<Tampon>>, plein: Vec<bool> }
impl<'a> Solveur<'a> {
    pub fn new(pg: &'a Page, vue: Vue, base: &[Posee]) -> Self {
        let mut rots = rots24();
        for p in base { for r in rots24() { let m = mm(&p.m, &r); if rots.len() < 160 && !rots.iter().any(|x| proche(x, &m)) { rots.push(m) } } }
        Self { fleches: false, debut: std::time::Instant::now(), plein: (0..pg.c.len()).map(|i| pg.plein(i)).collect(), pg, vue, rots, cache: HashMap::new() }
    }
    /// Une étape trop grosse ne bloque pas : on garde le mieux trouvé.
    fn trop_long(&self) -> bool { self.debut.elapsed().as_secs() > 90 }
    fn tampon(&mut self, n: &Neuve, r: usize) -> Arc<Tampon> {
        if let Some(t) = self.cache.get(&(n.cle, r)) { return t.clone() }
        let t = Arc::new(tampon(n, &self.rots[r], &self.vue));
        self.cache.insert((n.cle, r), t.clone());
        t
    }
    fn err1(&self, i: usize, c: F3) -> f32 { self.pg.p[i] * if self.plein[i] { erreur(c, self.pg.c[i]) } else { 55. } }
    fn depart(&self, base: &[Posee]) -> Etat {
        let im = dessiner(base, &self.vue, self.pg.fond, self.pg.w, self.pg.h);
        let e = (0..im.c.len()).map(|i| if im.id[i] >= 0 { self.err1(i, im.c[i]) } else { self.pg.vide[i] * self.pg.p[i] }).collect();
        Etat { l: base.to_vec(), poses: vec![], reste: vec![], c: im.c, z: im.z, e, gain: 0., incert: 0. }
    }
    /// Gain sur l'image, points visibles, points hors image.
    fn essai(&self, s: &Etat, t: &Tampon, p: F3, pas: usize) -> (f32, usize, usize) {
        let q = plus(mv(&self.vue.base(), p), [self.vue.x, self.vue.y, 0.]);
        let (x0, y0) = (q[0].round() as i32 + t.dx, q[1].round() as i32 + t.dy);
        let (mut g, mut n, mut hors) = (0f32, 0, 0);
        for y in (0..t.h as i32).step_by(pas) {
            let yy = y0 + y;
            for x in (0..t.w as i32).step_by(pas) {
                let j = (y * t.w as i32 + x) as usize;
                if !t.oui[j] { continue }
                let xx = x0 + x;
                if xx < 0 || yy < 0 || xx >= self.pg.w as i32 || yy >= self.pg.h as i32 { hors += 1; continue }
                let i = yy as usize * self.pg.w + xx as usize;
                if t.z[j] + q[2] > s.z[i] - 0.02 * self.vue.ech { g += s.e[i] - self.err1(i, t.c[j]); n += 1 }
            }
        }
        let k = pas * pas;
        (g * k as f32, n * k, hors * k)
    }
    fn ajouter(&self, s: &mut Etat, n: &Neuve, t: &Tampon, m: R3, p: F3, gain: f32, dec: F3) {
        let q = plus(mv(&self.vue.base(), plus(p, dec)), [self.vue.x, self.vue.y, 0.]);
        let (x0, y0) = (q[0].round() as i32 + t.dx, q[1].round() as i32 + t.dy);
        for y in 0..t.h as i32 { for x in 0..t.w as i32 {
            let j = (y * t.w as i32 + x) as usize;
            let (xx, yy) = (x0 + x, y0 + y);
            if !t.oui[j] || xx < 0 || yy < 0 || xx >= self.pg.w as i32 || yy >= self.pg.h as i32 { continue }
            let i = yy as usize * self.pg.w + xx as usize;
            if t.z[j] + q[2] > s.z[i] - 0.02 * self.vue.ech { s.e[i] = self.err1(i, t.c[j]); s.c[i] = t.c[j]; s.z[i] = t.z[j] + q[2] }
        } }
        s.l.extend(n.posee(&m, p));
        s.poses.push(Pose { cle: n.cle, m, t: p });
        s.gain += gain;
    }
    /// Places où la pièce s'accroche à ce qui est déjà monté. Compte les accroches.
    fn places(&self, s: &Etat, n: &Neuve, larges: bool) -> Vec<(usize, F3, u32, F3)> {
        let mut m: HashMap<(usize, [i32; 3]), (F3, u32, F3)> = HashMap::new();
        let mut met = |r: usize, t: F3, k: u32, d: F3| { let e = m.entry((r, t.map(|x| (x * 50.).round() as i32))).or_insert((t, 0, d)); e.1 += k };
        let (te, pr, ax) = libres(&s.l);
        // un ensemble de nombreuses pièces : quelques accroches bien réparties suffisent
        let un = |v: &[(F3, F3)]| -> Vec<(F3, F3)> { v.iter().step_by((v.len() / 40).max(1)).copied().collect() };
        let (nte, npr, nax) = (un(&n.te), un(&n.pr), un(&n.ax));
        for (r, m) in self.rots.iter().enumerate() {
            if r >= 24 && n.l.len() > 1 { break }
            let haut = mv(m, [0., 1., 0.]);
            let pp: Vec<F3> = npr.iter().filter(|a| a.1[1] > 0.98).map(|a| mv(m, a.0)).collect();
            for (a, d) in &te { if pt(*d, haut) > 0.98 { for q in &pp { met(r, moins(*a, *q), 1, *d) } } }
            for (a, d) in &nte { let (a, d) = (mv(m, *a), mv(m, *d)); for (b, e) in &pr { if pt(*e, d) > 0.98 { met(r, moins(*b, a), 1, d.map(|x| -x)) } } }
            for (a, d) in &nax { let (a, d) = (mv(m, *a), mv(m, *d)); for (b, e) in &ax { if pt(*e, d).abs() > 0.98 { for k in [-1., -0.5, 0., 0.5, 1.] { met(r, plus(moins(*b, a), d.map(|x| x * k)), 1, d) } } } }
            if larges {
                // posée à côté, sans accroche : même sol, grille d'un demi-tenon
                if r >= 4 { continue }
                let sol = s.l.iter().map(|p| p.t[1] + (0..8).map(|i| { let v = std::array::from_fn(|k| if i >> k & 1 == 1 { p.f.cmax[k] } else { p.f.cmin[k] }); mv(&p.m, v)[1] }).fold(f32::MAX, f32::min)).fold(f32::MAX, f32::min);
                let (mut a, mut b) = ([f32::MAX; 3], [f32::MIN; 3]);
                for p in &s.l { for i in 0..3 { a[i] = a[i].min(p.t[i]); b[i] = b[i].max(p.t[i]) } }
                let mut x = a[0].floor() - 10.;
                while x <= b[0] + 10. { let mut z = a[2].floor() - 10.; while z <= b[2] + 10. { met(r, [x + a[0] - a[0].floor(), sol - n.bas, z + a[2] - a[2].floor()], 0, [0., 1., 0.]); z += 0.5 } x += 0.5 }
            }
        }
        m.into_iter().map(|(k, v)| (k.0, v.0, v.1, v.2)).collect()
    }
    fn choc(&self, s: &Etat, n: &Neuve, m: &R3, t: F3) -> f32 {
        if n.vox.is_empty() { return 0. }
        let pts: Vec<F3> = n.vox.iter().map(|v| plus(mv(m, *v), t)).collect();
        let (mut a, mut b) = ([f32::MAX; 3], [f32::MIN; 3]);
        for p in &pts { for i in 0..3 { a[i] = a[i].min(p[i]); b[i] = b[i].max(p[i]) } }
        let mut k = 0;
        for p in &s.l {
            let (c, d) = boite(p);
            if (0..3).any(|i| d[i] < a[i] || c[i] > b[i]) { continue }
            let r = tr(&p.m);
            k += pts.iter().filter(|q| p.f.dedans(mv(&r, moins(**q, p.t)))).count()
        }
        k as f32 / pts.len() as f32
    }
    fn suites(&mut self, s: &Etat, n: &Neuve, garder: usize) -> Vec<Piste> {
        let mut o: Vec<Piste> = vec![];
        for tour in 0..2 {
            let l = self.places(s, n, tour == 1);
            for x in &l { self.tampon(n, x.0); }
            let moi = &*self;
            // beaucoup de places pour un gros ensemble : un premier tri rapide, puis le détail
            let travail: f64 = l.iter().map(|x| moi.cache[&(n.cle, x.0)].n as f64).sum::<f64>() * if moi.fleches { 30. } else { 1. };
            let grand = (travail / 6e7).sqrt().ceil().clamp(1., 12.) as usize;
            let mut l = l;
            if grand > 1 {
                let m: Vec<&[(usize, F3, u32, F3)]> = l.chunks(400).collect();
                let mut r: Vec<(f32, (usize, F3, u32, F3))> = paralleles(&m, |m| { let mut o = vec![]; for x in *m { if moi.trop_long() { break } let ta = &moi.cache[&(n.cle, x.0)]; if ta.n == 0 { continue } let mut e = moi.essai(s, ta, x.1, grand); if moi.fleches { for i in 1..30 { let q = moi.essai(s, ta, plus(x.1, x.3.map(|v| v * i as f32 * 0.5)), grand); if q.0 > e.0 { e = q } } } o.push((e.0 - 1.2 * (ta.n as f32 - e.1 as f32), *x)) } o }).into_iter().flatten().collect();
                r.sort_by(|a, b| b.0.total_cmp(&a.0));
                l = r.into_iter().take(500).map(|x| x.1).collect();
            }
            let pas = 1;
            let morceaux: Vec<&[(usize, F3, u32, F3)]> = l.chunks(200).collect();
            o.extend(paralleles(&morceaux, |m| { let mut o = vec![]; for &(r, t, k, d) in *m {
                if moi.trop_long() { break }
                let ta = moi.cache[&(n.cle, r)].clone();
                if ta.n == 0 { continue }
                let (mut g, mut vis, mut hors) = moi.essai(s, &ta, t, pas);
                let mut dec = [0.; 3];
                if moi.fleches { for i in 2..60 { for s_ in [1., -1.] {
                    // pièce dessinée au loin, au bout d'une flèche
                    if s_ < 0. && d[1].abs() > 0.9 && n.ax.is_empty() { continue }
                    let q = d.map(|x| x * s_ * i as f32 * 0.25);
                    let e = moi.essai(s, &ta, plus(t, q), pas);
                    if e.0 - 2. * ta.n as f32 > g && e.2 * 8 < ta.n { (g, vis, hors) = e; dec = q }
                } } }
                if hors * 4 > ta.n { continue }
                // presque cachée : peu crédible, sauf rien de mieux
                let cache = 1. - vis as f32 / ta.n as f32;
                let note = g - 1.2 * (cache * ta.n as f32) - hors as f32 * 20. + (k.min(8) as f32) * 0.004 * ta.n as f32 * 4. + if r < 4 { ta.n as f32 * 0.6 } else { 0. } - if k == 0 { 10. * ta.n as f32 } else { 0. };
                o.push((note, r, t, g, ta.n as f32, dec));
            } o }).into_iter().flatten());
            o.sort_by(|a, b| b.0.total_cmp(&a.0));
            o.truncate(3000);
            if o.first().is_some_and(|x| x.3 > 9. * x.4 * 0.5) { break }
        }
        let mut r = vec![];
        for x in o.into_iter().take(400) {
            let c = self.choc(s, n, &self.rots[x.1], x.2);
            if c > 0.3 { continue }
            r.push((x.0 - c * 60. * x.4, x.1, x.2, x.3, x.4, x.5));
            if r.len() >= garder * 6 { break }
        }
        r.sort_by(|a, b| b.0.total_cmp(&a.0));
        r.truncate(garder);
        r
    }
    /// Place toutes les pièces nouvelles. Rend les meilleures solutions, la première étant la plus probable.
    pub fn placer(&mut self, base: &[Posee], neuves: &[Neuve], large: usize) -> Vec<Solution> {
        let mut d = self.depart(base);
        d.reste = (0..neuves.len()).collect();
        let mut faisceau = vec![d];
        for _ in 0..neuves.len() {
            let mut suite: Vec<(f32, usize, usize, Piste)> = vec![];
            for (i, s) in faisceau.iter().enumerate() {
                let mut vus = vec![];
                for (j, &k) in s.reste.iter().enumerate() {
                    if vus.contains(&neuves[k].cle) { continue }
                    vus.push(neuves[k].cle);
                    for c in self.suites(s, &neuves[k], large) { suite.push((s.gain - s.incert + c.0, i, j, c)) }
                }
            }
            if suite.is_empty() { break }
            suite.sort_by(|a, b| b.0.total_cmp(&a.0));
            let mut nv: Vec<Etat> = vec![];
            let mut cles: Vec<Vec<(usize, [i32; 9])>> = vec![];
            for (_, i, j, (note, r, t, g, _, dec)) in suite {
                if nv.len() >= large { break }
                let mut s = faisceau[i].clone();
                let n = &neuves[s.reste.remove(j)];
                let ta = self.tampon(n, r);
                self.ajouter(&mut s, n, &ta, self.rots[r], t, g, dec);
                s.incert += g - note;
                let mut c: Vec<_> = s.poses.iter().map(|p| (p.cle, empreinte(&neuves.iter().find(|n| n.cle == p.cle).unwrap().posee(&p.m, p.t)))).collect();
                c.sort();
                if cles.contains(&c) { continue }
                cles.push(c);
                nv.push(s)
            }
            faisceau = nv
        }
        faisceau.sort_by(|a, b| (b.gain - b.incert).total_cmp(&(a.gain - a.incert)));
        faisceau.into_iter().map(|s| Solution { err: mesurer(&s.l, &self.vue, self.pg, false), gain: s.gain - s.incert, poses: s.poses, vue: self.vue }).collect()
    }
}
/// Accroches encore libres : ni tenon déjà couvert, ni prise déjà occupée.
fn libres(l: &[Posee]) -> (Vec<(F3, F3)>, Vec<(F3, F3)>, Vec<(F3, F3)>) {
    let (te, pr, ax) = accroches(l);
    let cle = |a: &(F3, F3)| -> [i32; 6] { std::array::from_fn(|i| if i < 3 { (a.0[i] * 10.).round() as i32 } else { a.1[i - 3].round() as i32 }) };
    let (kt, kp): (std::collections::HashSet<_>, std::collections::HashSet<_>) = (te.iter().map(cle).collect(), pr.iter().map(cle).collect());
    (te.into_iter().filter(|a| !kp.contains(&cle(a))).collect(), pr.into_iter().filter(|a| !kt.contains(&cle(a))).collect(), ax)
}
/// Même empreinte = même aspect (une pièce symétrique peut être tournée sans rien changer).
fn empreinte(l: &[Posee]) -> [i32; 9] {
    let (mut a, mut b, mut c) = ([f32::MAX; 3], [f32::MIN; 3], [0f32; 3]);
    for p in l { let (d, e) = boite(p); for i in 0..3 { a[i] = a[i].min(d[i]); b[i] = b[i].max(e[i]) } for x in &p.f.tenons { c = plus(c, plus(mv(&p.m, x.0), p.t)) } if p.f.tenons.is_empty() { for v in p.f.vox.iter().step_by(7) { c = plus(c, plus(mv(&p.m, *v), p.t).map(|x| x * 0.05)) } } }
    std::array::from_fn(|i| ([a, b, c][i / 3][i % 3] * 10.).round() as i32)
}
pub fn boite(p: &Posee) -> (F3, F3) {
    let (mut a, mut b) = ([f32::MAX; 3], [f32::MIN; 3]);
    for i in 0..8 { let v = plus(mv(&p.m, std::array::from_fn(|k| if i >> k & 1 == 1 { p.f.cmax[k] } else { p.f.cmin[k] })), p.t); for k in 0..3 { a[k] = a[k].min(v[k]); b[k] = b[k].max(v[k]) } }
    (a, b)
}
/// Part de la pièce qui entre dans les autres (0 = aucun choc).
pub fn choc(a: &Posee, l: &[Posee]) -> f32 {
    if a.f.vox.is_empty() { return 0. }
    let pts: Vec<F3> = a.f.vox.iter().map(|v| plus(mv(&a.m, *v), a.t)).collect();
    let (c, d) = boite(a);
    let k: usize = l.iter().filter(|p| { let (e, f) = boite(p); (0..3).all(|i| f[i] >= c[i] && e[i] <= d[i]) }).map(|p| { let r = tr(&p.m); pts.iter().filter(|q| p.f.dedans(mv(&r, moins(**q, p.t)))).count() }).sum();
    k as f32 / pts.len() as f32
}
/// La pièce touche-t-elle une autre ?
pub fn touche(a: &Posee, l: &[Posee]) -> bool {
    let (c, d) = boite(a);
    l.iter().any(|p| { let (e, f) = boite(p); (0..3).all(|i| f[i] >= c[i] - 0.06 && e[i] <= d[i] + 0.06) })
}
