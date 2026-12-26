//! Pièces qui changent de forme : câbles et tuyaux souples courbés, charnières complètes pliées. On part toujours de la vraie pièce LDraw.
use crate::pieces::*;

fn ecrire(titre: &str, tri: &[[V3; 3]], lig: &[[V3; 2]]) -> String {
    let n = |v: &V3| v.map(|x| format!("{}", (x * 1000.).round() / 1000. + 0.)).join(" ");
    let mut o = format!("0 {titre}\n");
    for t in tri { o += &format!("3 16 {} {} {}\n", n(&t[0]), n(&t[1]), n(&t[2])) }
    for l in lig { o += &format!("2 24 {} {}\n", n(&l[0]), n(&l[1])) }
    o
}
fn moins(a: V3, b: V3) -> V3 { std::array::from_fn(|i| a[i] - b[i]) }
fn fois(a: V3, k: f64) -> V3 { a.map(|x| x * k) }
fn pt(a: V3, b: V3) -> f64 { (0..3).map(|i| a[i] * b[i]).sum() }
fn cx(a: V3, b: V3) -> V3 { [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]] }
fn unit(a: V3) -> V3 { fois(a, 1. / pt(a, a).sqrt().max(1e-9)) }
/// Coupe un polygone par x < c (dessous) et x > c (dessus).
fn trancher(p: &[V3], c: f64) -> (Vec<V3>, Vec<V3>) {
    let (mut a, mut b) = (vec![], vec![]);
    for i in 0..p.len() {
        let (u, v) = (p[i], p[(i + 1) % p.len()]);
        if u[0] <= c { a.push(u) }
        if u[0] >= c { b.push(u) }
        if (u[0] - c) * (v[0] - c) < 0. { let k = (c - u[0]) / (v[0] - u[0]); let w = add(u, fois(moins(v, u), k)); a.push(w); b.push(w) }
    }
    (a, b)
}
/// `k` : départ, arrivée, direction au départ, direction à l'arrivée (repère de l'application, en tenons). La longueur de la pièce est gardée.
pub fn courber(b: &mut Biblio, dessin: &str, k: &[[f32; 3]; 4]) -> Option<String> {
    let nom = b.trouver(&format!("{dessin}.dat"))?;
    let g = b.geo(&nom, 0);
    let (mut a0, mut a1) = ([f64::MAX; 3], [f64::MIN; 3]);
    for v in g.tri.iter().flatten() { for i in 0..3 { a0[i] = a0[i].min(v[i]); a1[i] = a1[i].max(v[i]) } }
    // la longueur devient x
    let long = (0..3).max_by(|a, b| (a1[*a] - a0[*a]).total_cmp(&(a1[*b] - a0[*b])))?;
    let (u, w) = ((long + 1) % 3, (long + 2) % 3);
    let l = a1[long] - a0[long];
    let (cu, cw) = ((a0[u] + a1[u]) / 2., (a0[w] + a1[w]) / 2.);
    let local = |v: V3| -> V3 { [v[long] - a0[long], v[u] - cu, v[w] - cw] };
    let ld = |v: [f32; 3], s: f64| -> V3 { [v[0] as f64 * s, -v[1] as f64 * s, -v[2] as f64 * s] };
    let (p0, p3) = (ld(k[0], 20.), ld(k[1], 20.));
    let droit = moins(p3, p0);
    let dir = |v: [f32; 3]| { let d = ld(v, 1.); if pt(d, d) < 1e-6 { unit(droit) } else { unit(d) } };
    let (d0, d3) = (dir(k[2]), dir(k[3]));
    const N: usize = 240;
    let points = |m: f64| -> Vec<V3> { let (p1, p2) = (add(p0, fois(d0, m)), moins(p3, fois(d3, m))); (0..=N).map(|i| { let t = i as f64 / N as f64; let s = 1. - t; add(add(fois(p0, s * s * s), fois(p1, 3. * s * s * t)), add(fois(p2, 3. * s * t * t), fois(p3, t * t * t))) }).collect() };
    let mesure = |p: &[V3]| p.windows(2).map(|w| { let d = moins(w[1], w[0]); pt(d, d).sqrt() }).sum::<f64>();
    // plus les bouts tirent, plus la courbe est longue : on cherche la bonne longueur
    let (mut bas, mut haut) = (0., l * 2.5);
    for _ in 0..40 { let m = (bas + haut) / 2.; if mesure(&points(m)) < l { bas = m } else { haut = m } }
    let p = points((bas + haut) / 2.);
    let mut s = vec![0.];
    for w in p.windows(2) { let d = moins(w[1], w[0]); s.push(s[s.len() - 1] + pt(d, d).sqrt()) }
    let tout = s[N].max(1e-6);
    // repère qui suit la courbe sans tourner sur lui-même
    let tan: Vec<V3> = (0..=N).map(|i| unit(moins(p[(i + 1).min(N)], p[i.saturating_sub(1)]))).collect();
    let mut n0 = unit(cx(if tan[0][1].abs() < 0.9 { [0., 1., 0.] } else { [1., 0., 0.] }, tan[0]));
    let mut nor = vec![];
    for t in &tan { n0 = unit(moins(n0, fois(*t, pt(n0, *t)))); nor.push(n0) }
    let tordre = |v: V3| -> V3 {
        let x = (v[0] / l).clamp(0., 1.) * tout;
        let i = s.partition_point(|q| *q < x).clamp(1, N);
        let f = ((x - s[i - 1]) / (s[i] - s[i - 1]).max(1e-9)).clamp(0., 1.);
        let m = |a: V3, b: V3| add(fois(a, 1. - f), fois(b, f));
        let (c, t, n) = (m(p[i - 1], p[i]), unit(m(tan[i - 1], tan[i])), unit(m(nor[i - 1], nor[i])));
        add(add(c, fois(n, v[1])), fois(cx(t, n), v[2]))
    };
    let pas = (l / 44.).max(4.);
    let mut tri = vec![];
    for q in &g.tri {
        let mut reste = q.map(local).to_vec();
        let (x0, x1) = (reste.iter().map(|v| v[0]).fold(f64::MAX, f64::min), reste.iter().map(|v| v[0]).fold(f64::MIN, f64::max));
        let mut c = ((x0 / pas).floor() + 1.) * pas;
        while c < x1 - 1e-6 && reste.len() >= 3 { let (a, b) = trancher(&reste, c); for i in 2..a.len() { tri.push([a[0], a[i - 1], a[i]].map(tordre)) } reste = b; c += pas }
        for i in 2..reste.len() { tri.push([reste[0], reste[i - 1], reste[i]].map(tordre)) }
    }
    let mut lig = vec![];
    for q in &g.lig {
        let [a, b] = q.map(local);
        let n = (((b[0] - a[0]).abs() / pas).ceil() as usize).max(1);
        for i in 0..n { let e = |i: usize| add(a, fois(moins(b, a), i as f64 / n as f64)); lig.push([tordre(e(i)), tordre(e(i + 1))]) }
    }
    Some(ecrire(&b.description(&nom), &tri, &lig))
}
/// Charnière complète : la seconde moitié tourne autour de l'axe de la première.
pub fn plier(b: &mut Biblio, dessin: &str, angle: f32) -> Option<String> {
    if !pliable(dessin) { return None }
    let titre = b.description(&b.trouver(&format!("{dessin}.dat"))?);
    let (fixe, mobile) = (b.geo("2429.dat", 0), b.geo("2430.dat", 0));
    let (c, s) = ((angle as f64).to_radians().cos(), (angle as f64).to_radians().sin());
    let t = |v: V3| [v[0] * c + v[2] * s, v[1], -v[0] * s + v[2] * c];
    let mut tri = fixe.tri.clone();
    let mut lig = fixe.lig.clone();
    tri.extend(mobile.tri.iter().map(|q| q.map(t)));
    lig.extend(mobile.lig.iter().map(|q| q.map(t)));
    Some(ecrire(&titre, &tri, &lig))
}
pub fn pliable(d: &str) -> bool { matches!(d, "2429c01" | "73983") }
/// Pièce longue et souple : câble, tuyau, ficelle.
pub fn souple(desc: &str) -> bool { let d = desc.to_lowercase(); ["flexible", "hose", "tube", "string", "chain", "rubber band"].iter().any(|m| d.contains(m)) }

#[cfg(test)]
mod essais {
    use super::*;
    #[test] fn cable() {
        let mut b = crate::atelier::biblio(std::path::Path::new(concat!(env!("CARGO_MANIFEST_DIR"), "/donnees/pieces.bin"))).unwrap();
        let t = courber(&mut b, "27965", &[[0., 0., 0.], [10., 0., 0.], [0., 1., 0.], [0., -1., 0.]]).unwrap();
        let v: Vec<V3> = t.lines().filter(|l| l.starts_with("3 ")).flat_map(|l| { let n: Vec<f64> = l.split(' ').skip(2).map(|x| x.parse().unwrap()).collect(); n.chunks(3).map(|c| [c[0], c[1], c[2]]).collect::<Vec<_>>() }).collect();
        let (x, y) = (v.iter().map(|v| v[0]).fold(f64::MIN, f64::max), v.iter().map(|v| v[1]).fold(f64::MAX, f64::min));
        // les bouts sont à 10 tenons (200 unités), et le câble monte bien entre les deux
        assert!((x - 200.).abs() < 25. && y < -60., "{x} {y}");
        assert!(plier(&mut b, "2429c01", 90.).is_some() && plier(&mut b, "3001", 90.).is_none());
    }
}
