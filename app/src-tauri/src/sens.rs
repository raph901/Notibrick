//! Dans quel ordre poser les pièces d'une étape, et par où chacune arrive (dessus, dessous, côté), sans traverser le modèle.
use crate::{moteur::*, vision::*};
use std::time::Instant;

/// Une pièce, ou un sous-ensemble entier, à poser.
pub struct Objet { pub l: Vec<Posee>, pub haut: F3, pub groupe: bool }
struct Prep { pts: Vec<F3>, te: Vec<(F3, F3)>, pr: Vec<(F3, F3)>, ax: Vec<(F3, F3)>, b: (F3, F3) }
fn unir(l: &[(F3, F3)]) -> (F3, F3) { l.iter().fold(([f32::MAX; 3], [f32::MIN; 3]), |a, b| (std::array::from_fn(|i| a.0[i].min(b.0[i])), std::array::from_fn(|i| a.1[i].max(b.1[i])))) }
fn preparer(o: &Objet) -> Prep {
    let v: Vec<F3> = o.l.iter().flat_map(|p| p.f.vox.iter().map(|v| plus(mv(&p.m, *v), p.t))).collect();
    let pas = (v.len() / if o.groupe { 700 } else { 260 }).max(1);
    let (te, pr, ax) = accroches(&o.l);
    Prep { pts: v.into_iter().step_by(pas).collect(), te, pr, ax, b: unir(&o.l.iter().map(boite).collect::<Vec<_>>()) }
}
fn proches(a: F3, b: F3) -> bool { (0..3).all(|i| (a[i] - b[i]).abs() < 0.13) }
/// Voisins : pièces déjà là, avec leur boîte.
struct Decor { l: Vec<(Posee, F3, F3, R3)> }
impl Decor {
    fn new(l: &[Posee]) -> Self { Self { l: l.iter().map(|p| { let b = boite(p); (p.clone(), b.0, b.1, tr(&p.m)) }).collect() } }
    fn pres(&self, a: F3, b: F3) -> Vec<usize> { (0..self.l.len()).filter(|i| (0..3).all(|k| self.l[*i].2[k] >= a[k] - 0.1 && self.l[*i].1[k] <= b[k] + 0.1)).collect() }
    fn dedans(&self, i: usize, q: F3) -> bool { let p = &self.l[i]; (0..3).all(|k| q[k] >= p.1[k] && q[k] <= p.2[k]) && p.0.f.dedans(mv(&p.3, moins(q, p.0.t))) }
    /// Part de la pièce qui traverse le décor en venant de `d`.
    fn bloque(&self, o: &Prep, d: F3, loin: f32) -> f32 {
        if o.pts.is_empty() { return 0. }
        let f = d.map(|x| x * loin);
        let (a, b): (F3, F3) = (std::array::from_fn(|i| o.b.0[i] + f[i].min(0.)), std::array::from_fn(|i| o.b.1[i] + f[i].max(0.)));
        let v = self.pres(a, b);
        if v.is_empty() { return 0. }
        let mut n = 0;
        for p in &o.pts {
            // déjà dans la matière à l'arrivée (pièces emboîtées) : ne compte pas
            if v.iter().any(|i| self.dedans(*i, *p)) { continue }
            let mut t = 0.12;
            while t < loin { let q = plus(*p, d.map(|x| x * t)); if v.iter().any(|i| self.dedans(*i, q)) { n += 1; break } t += if t < 1.2 { 0.11 } else { 0.2 } }
        }
        n as f32 / o.pts.len() as f32
    }
}
/// Rend l'ordre de pose et, pour chaque objet, la direction d'où il vient. `vue` : comment le modèle est tourné sur la page.
pub fn planifier(base: &[Posee], objets: &[Objet], vue: &R3, fin: Instant) -> Vec<(usize, F3)> {
    let n = objets.len();
    let pr: Vec<Prep> = objets.iter().map(preparer).collect();
    let decor = Decor::new(base);
    let ici: Vec<Decor> = objets.iter().map(|o| Decor::new(&o.l)).collect();
    // accroches de la base, seulement autour
    let zone = unir(&pr.iter().map(|p| p.b).collect::<Vec<_>>());
    let autour: Vec<Posee> = decor.pres(zone.0, zone.1).into_iter().map(|i| decor.l[i].0.clone()).collect();
    let (bt, bp, ba) = accroches(&autour);
    let colle = |a: &Prep, l: &[Posee]| l.iter().any(|p| { let (e, f) = boite(p); (0..3).all(|i| f[i] >= a.b.0[i] - 0.06 && e[i] <= a.b.1[i] + 0.06) });
    let sol: Vec<bool> = pr.iter().map(|p| colle(p, &autour)).collect();
    let lien: Vec<Vec<bool>> = (0..n).map(|i| (0..n).map(|j| i != j && colle(&pr[i], &objets[j].l)).collect()).collect();
    // tout ce qui reste tient-il encore ensemble ?
    let tient = |r: &[usize]| -> bool {
        if r.is_empty() { return true }
        let mut vu: Vec<usize> = if base.is_empty() { vec![r[0]] } else { r.iter().copied().filter(|i| sol[*i]).collect() };
        let mut k = 0;
        while k < vu.len() { let i = vu[k]; k += 1; for j in r { if lien[i][*j] && !vu.contains(j) { vu.push(*j) } } }
        vu.len() == r.len()
    };
    let axes: [F3; 6] = [[0., 1., 0.], [1., 0., 0.], [-1., 0., 0.], [0., 0., 1.], [0., 0., -1.], [0., -1., 0.]];
    let noter = |i: usize, autres: &[usize]| -> (f32, F3) {
        let (o, p) = (&objets[i], &pr[i]);
        // directions imposées par les accroches : une pièce posée sur des tenons vient de leur côté ; si ses tenons entrent dans le modèle, elle vient de l'autre
        let mut c: Vec<(F3, f32)> = vec![];
        let met = |c: &mut Vec<(F3, f32)>, d: F3, v: f32| match c.iter_mut().find(|x| pt(x.0, d) > 0.97) { Some(x) => x.1 += v, None => c.push((d, v)) };
        let (mut t2, mut p2, mut a2) = (vec![], vec![], vec![]);
        for j in autres { t2.extend(pr[*j].te.iter().copied()); p2.extend(pr[*j].pr.iter().copied()); a2.extend(pr[*j].ax.iter().copied()) }
        for (a, d) in &p.pr { if bt.iter().chain(&t2).any(|(b, e)| pt(*d, *e) > 0.97 && proches(*a, *b)) { met(&mut c, *d, 1.) } }
        for (a, d) in &p.te { if bp.iter().chain(&p2).any(|(b, e)| pt(*d, *e) > 0.97 && proches(*a, *b)) { met(&mut c, d.map(|x| -x), 1.) } }
        let studs = !c.is_empty();
        if !studs { for (a, d) in &p.ax { if ba.iter().chain(&a2).any(|(b, e)| { let v = moins(*b, *a); let l = pt(v, *d); pt(*d, *e).abs() > 0.97 && l.abs() < 1.6 && pt(v, v) - l * l < 0.02 }) { met(&mut c, *d, 0.5); met(&mut c, d.map(|x| -x), 0.5) } } }
        let lie = !c.is_empty();
        let total: f32 = c.iter().map(|x| x.1).sum::<f32>().max(1.);
        let mut l: Vec<(F3, f32)> = c.iter().map(|x| (x.0, if studs { 0.12 * (1. - x.1 / total) } else { 0. })).collect();
        for d in std::iter::once(o.haut).chain(axes) { if !l.iter().any(|x| pt(x.0, d) > 0.97) { l.push((d, if lie { 0.55 } else { 0. })) } }
        let loin = if o.groupe { 6. } else { 3.2 };
        let mut m = (f32::MAX, o.haut);
        for (d, prix) in l {
            let mut b = if Instant::now() > fin { 0. } else { decor.bloque(p, d, loin) };
            if Instant::now() < fin { for j in autres { b = b.max(ici[*j].bloque(p, d, loin)) } }
            // à égalité : par dessus, puis du côté qu'on voit, puis par dessous
            let w = mv(vue, d);
            let vu = if w[1] > 0.7 { 0. } else if w[1] > -0.7 { 0.05 - 0.02 * (w[0] * 0.5 + w[2] * 0.8) } else { 0.08 };
            let s = (b - 0.015).max(0.) * 2.5 + prix + vu;
            if s < m.0 { m = (s, d) }
        }
        m
    };
    // on démonte en pensée, du plus facile à enlever au plus coincé, puis on retourne l'ordre
    let mut reste: Vec<usize> = (0..n).collect();
    let mut o = vec![];
    let libre = tient(&reste);
    while !reste.is_empty() {
        let choix: Vec<usize> = if n > 40 { vec![*reste.last().unwrap()] } else { reste.clone() };
        let notes: Vec<(f32, usize, F3)> = paralleles(&choix, |i| {
            let r: Vec<usize> = reste.iter().copied().filter(|j| j != i).collect();
            let (s, d) = noter(*i, &r);
            let h = mv(vue, [(pr[*i].b.0[0] + pr[*i].b.1[0]) / 2., (pr[*i].b.0[1] + pr[*i].b.1[1]) / 2., (pr[*i].b.0[2] + pr[*i].b.1[2]) / 2.])[1];
            (s * 2. + if !libre || tient(&r) { 0. } else { 0.6 } - h * 0.02, *i, d)
        });
        let Some(b) = notes.into_iter().min_by(|a, b| a.0.total_cmp(&b.0)) else { break };
        reste.retain(|x| *x != b.1);
        o.push((b.1, b.2));
    }
    o.reverse();
    o
}

#[cfg(test)]
mod essais {
    use super::*;
    use crate::atelier::biblio;
    #[test] fn dessus_dessous() {
        let mut f = Formes::new(biblio(std::path::Path::new(concat!(env!("CARGO_MANIFEST_DIR"), "/donnees/pieces.bin"))).unwrap());
        let mut p = |n: &str, t: F3| Posee { f: f.forme(n).unwrap(), m: I3, t, c: faces([200.; 3]) };
        let fin = || Instant::now() + std::time::Duration::from_secs(20);
        let base = [p("3001", [0., 1.2, 0.])];
        let ob = |x: Posee| Objet { haut: [0., 1., 0.], groupe: false, l: vec![x] };
        // sur la brique : par dessus ; sous la brique : par dessous
        assert!(planifier(&base, &[ob(p("3020", [0., 1.6, 0.]))], &I3, fin())[0].1[1] > 0.9);
        assert!(planifier(&base, &[ob(p("3020", [0., 0., 0.]))], &I3, fin())[0].1[1] < -0.9);
        // une plaque dessous puis une autre encore dessous : la plus haute d'abord
        let r = planifier(&base, &[ob(p("3020", [0., -0.4, 0.])), ob(p("3020", [0., 0., 0.]))], &I3, fin());
        assert_eq!((r[0].0, r[1].0), (1, 0));
        assert!(r.iter().all(|x| x.1[1] < -0.9));
        // un étage déjà là au-dessus : la pièce glissée entre deux ne traverse pas le toit
        let toit = [p("3001", [0., 1.2, 0.]), p("3001", [0., 3.6, 0.])];
        let d = planifier(&toit, &[ob(p("3022", [4., 2.4, 0.]))], &I3, fin())[0].1;
        assert!(d[1] > -0.9);
    }
}
