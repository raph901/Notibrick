//! Bibliothèque de pièces LDraw compactée (outils/biblio.py) et géométrie prête à afficher.
use serde_json::Value;
use std::{collections::HashMap, io::Read, sync::Arc};

pub type V3 = [f64; 3];
pub type M3 = [[f64; 3]; 3];
pub const ID: M3 = [[1., 0., 0.], [0., 1., 0.], [0., 0., 1.]];
pub fn mul(a: &M3, b: &M3) -> M3 { std::array::from_fn(|i| std::array::from_fn(|j| (0..3).map(|k| a[i][k] * b[k][j]).sum())) }
pub fn app(m: &M3, v: V3) -> V3 { std::array::from_fn(|i| m[i][0] * v[0] + m[i][1] * v[1] + m[i][2] * v[2]) }
pub fn add(a: V3, b: V3) -> V3 { [a[0] + b[0], a[1] + b[1], a[2] + b[2]] }
fn sub(a: V3, b: V3) -> V3 { [a[0] - b[0], a[1] - b[1], a[2] - b[2]] }
fn dot(a: V3, b: V3) -> f64 { a[0] * b[0] + a[1] * b[1] + a[2] * b[2] }
fn vect(a: V3, b: V3) -> V3 { [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]] }
pub fn det(m: &M3) -> f64 { dot(m[0], vect(m[1], m[2])) }

/// Une ligne « 1 » : couleur, position, rotation, fichier.
pub struct Ligne1 { pub couleur: String, pub t: V3, pub m: M3, pub nom: String }
pub fn ligne1(l: &str) -> Option<Ligne1> {
    let mut p = l.split_whitespace();
    if p.next()? != "1" { return None }
    let couleur = p.next()?.to_string();
    let mut v = [0f64; 12];
    for x in &mut v { *x = p.next()?.parse().ok().filter(|f: &f64| f.is_finite())? }
    let nom = p.collect::<Vec<_>>().join(" ").to_lowercase().replace('\\', "/");
    (!nom.is_empty()).then_some(Ligne1 { couleur, t: [v[0], v[1], v[2]], m: [[v[3], v[4], v[5]], [v[6], v[7], v[8]], [v[9], v[10], v[11]]], nom })
}

#[derive(Default)]
pub struct Geo { pub tri: Vec<[V3; 3]>, pub lig: Vec<[V3; 2]> }
/// Géométrie compactée pour la page (positions en millièmes de tenon, y vers le haut).
pub struct Pack { pub pos: Vec<[i32; 3]>, pub nor: Vec<[i8; 3]>, pub idx: Vec<[u32; 3]>, pub ar: Vec<[i32; 6]> }

pub struct Biblio {
    octets: Vec<u8>, debut: usize, blocs: Vec<usize>,
    index: HashMap<String, (usize, usize, usize, String)>, versions: HashMap<String, String>,
    cache_bloc: HashMap<usize, Arc<Vec<u8>>>, geo: HashMap<String, Arc<Geo>>,
    /// Pièces fournies dans le fichier du modèle lui-même.
    pub perso: HashMap<String, String>,
}
fn degonfle(b: &[u8]) -> Option<Vec<u8>> {
    let mut o = vec![];
    flate2::read::ZlibDecoder::new(b).read_to_end(&mut o).ok()?;
    Some(o)
}
impl Biblio {
    pub fn lire(octets: Vec<u8>) -> Option<Self> {
        let n = u32::from_le_bytes(octets.get(..4)?.try_into().ok()?) as usize;
        let v: Value = serde_json::from_slice(&degonfle(octets.get(4..4 + n)?)?).ok()?;
        let u = |x: &Value| x.as_u64().map(|x| x as usize);
        let index = v["f"].as_object()?.iter().filter_map(|(k, a)| Some((k.clone(), (u(&a[0])?, u(&a[1])?, u(&a[2])?, a[3].as_str().unwrap_or("").to_string())))).collect();
        let versions = v["v"].as_object()?.iter().filter_map(|(k, a)| Some((k.clone(), a.as_str()?.to_string()))).collect();
        Some(Self { debut: 4 + n, blocs: v["b"].as_array()?.iter().filter_map(u).collect(), octets, index, versions, cache_bloc: HashMap::new(), geo: HashMap::new(), perso: HashMap::new() })
    }
    pub fn vide() -> Self { Self { octets: vec![], debut: 0, blocs: vec![], index: HashMap::new(), versions: HashMap::new(), cache_bloc: HashMap::new(), geo: HashMap::new(), perso: HashMap::new() } }
    pub(crate) fn texte(&mut self, n: &str) -> Option<String> {
        if let Some(t) = self.perso.get(n) { return Some(t.clone()) }
        let (b, o, l) = self.index.get(n).map(|x| (x.0, x.1, x.2))?;
        if !self.cache_bloc.contains_key(&b) {
            if self.cache_bloc.len() > 60 { self.cache_bloc.clear() }
            let d = degonfle(self.octets.get(self.debut + *self.blocs.get(b)?..self.debut + *self.blocs.get(b + 1)?)?)?;
            self.cache_bloc.insert(b, Arc::new(d));
        }
        Some(String::from_utf8_lossy(self.cache_bloc[&b].get(o..o + l)?).into_owned())
    }
    /// Vrai nom de fichier d'une pièce, en acceptant une version proche (motif imprimé, moule voisin).
    pub fn trouver(&self, nom: &str) -> Option<String> {
        let mut n = self.chercher(nom)?;
        // une pièce renommée renvoie à son nouveau numéro
        for _ in 0..4 {
            match self.index.get(&n).and_then(|x| x.3.strip_prefix("~Moved to ")).map(|c| format!("{}.dat", c.trim().to_lowercase().replace('\\', "/"))) { Some(c) if self.index.contains_key(&c) => n = c, _ => break }
        }
        Some(n)
    }
    fn chercher(&self, nom: &str) -> Option<String> {
        let ok = |n: &str| self.perso.contains_key(n) || self.index.get(n).is_some_and(|x| !x.3.is_empty());
        if ok(nom) { return Some(nom.into()) }
        if let Some(v) = self.versions.get(nom) { return Some(v.clone()) }
        let s = nom.strip_suffix(".dat")?;
        let ch = s.bytes().take_while(u8::is_ascii_digit).count();
        if ch < 3 { return None }
        let (base, reste) = s.split_at(ch);
        let mut essais = vec![];
        if let Some(c) = reste.chars().next().filter(|c| c.is_ascii_lowercase() && *c != 'p') { essais.push(format!("{base}{c}.dat")) }
        essais.push(format!("{base}.dat"));
        essais.extend(["a", "b", "c"].map(|c| format!("{base}{c}.dat")));
        // un ensemble (c01) n'est pas la pièce seule
        if reste.contains('c') && reste.len() > 1 && !reste.starts_with('p') { return None }
        essais.into_iter().find(|n| ok(n))
    }
    pub fn description(&self, nom: &str) -> String {
        if let Some(t) = self.perso.get(nom) { return t.lines().next().unwrap_or("").trim_start_matches('0').trim().chars().take(80).collect() }
        self.index.get(nom).map(|x| x.3.clone()).unwrap_or_default()
    }
    pub fn geo(&mut self, nom: &str, prof: u8) -> Arc<Geo> {
        if let Some(g) = self.geo.get(nom) { return g.clone() }
        let mut g = Geo::default();
        let t = if prof < 24 { self.texte(nom) } else { None }.unwrap_or_default();
        let (mut cw, mut inv) = (false, false);
        for l in t.lines() {
            match l.as_bytes().first() {
                Some(b'0') if l.starts_with("0B") || l.contains("BFC") => for w in l.split_whitespace() {
                    match w { "CW" => cw = true, "CCW" => cw = false, "INVERTNEXT" => inv = true, _ => {} }
                },
                Some(b'1') => {
                    if let Some(r) = ligne1(l) {
                        let e = self.geo(&r.nom, prof + 1);
                        let retourne = (det(&r.m) < 0.) ^ inv;
                        let f = |v: V3| add(app(&r.m, v), r.t);
                        g.tri.extend(e.tri.iter().map(|q| { let q = q.map(f); if retourne { [q[2], q[1], q[0]] } else { q } }));
                        g.lig.extend(e.lig.iter().map(|q| q.map(f)));
                    }
                    inv = false
                }
                Some(c @ b'2'..=b'4') => {
                    let v: Vec<f64> = l.split_whitespace().skip(if self.perso.contains_key(nom) { 2 } else { 1 }).filter_map(|x| x.parse().ok()).collect();
                    let p: Vec<V3> = v.chunks_exact(3).map(|c| [c[0], c[1], c[2]]).collect();
                    let mut tri = |a: V3, b: V3, c: V3| g.tri.push(if cw { [c, b, a] } else { [a, b, c] });
                    match (c, p.len()) {
                        (b'2', 2..) => g.lig.push([p[0], p[1]]),
                        (b'3', 3..) => tri(p[0], p[1], p[2]),
                        (b'4', 4..) => { tri(p[0], p[1], p[2]); tri(p[0], p[2], p[3]) }
                        _ => {}
                    }
                    inv = false
                }
                _ => {}
            }
        }
        let g = Arc::new(g);
        self.geo.insert(nom.into(), g.clone());
        g
    }
    /// Boîte de la pièce, en tenons, repère de l'application.
    pub fn boite(&mut self, nom: &str) -> (V3, V3) {
        let g = self.geo(nom, 0);
        let mut b = ([f64::MAX; 3], [f64::MIN; 3]);
        for v in g.tri.iter().flatten() { let v = monde(*v); for i in 0..3 { b.0[i] = b.0[i].min(v[i]); b.1[i] = b.1[i].max(v[i]) } }
        if g.tri.is_empty() { ([-0.5, -1.2, -0.5], [0.5, 0., 0.5]) } else { b }
    }
    /// Toutes les pièces entières (nom de fichier, description), pour la recherche.
    pub fn catalogue(&self) -> impl Iterator<Item = (&str, &str)> { self.index.iter().filter(|x| !x.1.3.is_empty() && !x.1.3.starts_with('~') && !x.0.contains('/')).map(|x| (x.0.as_str(), x.1.3.as_str())) }
    pub fn geo_vider(&mut self) { self.geo.clear(); self.cache_bloc.clear() }
    pub fn pack(&mut self, nom: &str) -> Pack { compacter(&self.geo(nom, 0)) }
}
/// LDraw (y vers le bas, 20 unités par tenon) -> application.
pub fn monde(v: V3) -> V3 { [v[0] / 20., -v[1] / 20., -v[2] / 20.] }

fn compacter(g: &Geo) -> Pack {
    let q = |v: V3| -> [i32; 3] { monde(v).map(|x| (x * 1000.).round().clamp(-32767., 32767.) as i32) };
    let mut faces: Vec<([[i32; 3]; 3], V3, f64)> = vec![];
    for t in &g.tri {
        let t = t.map(monde);
        let n = vect(sub(t[1], t[0]), sub(t[2], t[0]));
        let a = dot(n, n).sqrt();
        if a > 1e-7 { faces.push((t.map(|v| v.map(|x| (x * 1000.).round().clamp(-32767., 32767.) as i32)), n.map(|x| x / a), a)) }
    }
    let mut autour: HashMap<[i32; 3], Vec<usize>> = HashMap::new();
    for (i, f) in faces.iter().enumerate() { for v in f.0 { autour.entry(v).or_default().push(i) } }
    let lim = 34f64.to_radians().cos();
    let (mut vus, mut p) = (HashMap::new(), Pack { pos: vec![], nor: vec![], idx: vec![], ar: vec![] });
    for f in &faces {
        let tr = f.0.map(|v| {
            let mut n = [0.; 3];
            for &j in &autour[&v] { let h = &faces[j]; if dot(h.1, f.1) > lim { n = add(n, h.1.map(|x| x * h.2)) } }
            let l = dot(n, n).sqrt().max(1e-9);
            let n = n.map(|x| (x / l * 127.).round() as i8);
            *vus.entry((v, n)).or_insert_with(|| { p.pos.push(v); p.nor.push(n); p.pos.len() as u32 - 1 })
        });
        if tr[0] != tr[1] && tr[1] != tr[2] && tr[0] != tr[2] { p.idx.push(tr) }
    }
    let mut ar: Vec<[i32; 6]> = g.lig.iter().map(|l| { let (a, b) = (q(l[0]), q(l[1])); let (a, b) = if a <= b { (a, b) } else { (b, a) }; [a[0], a[1], a[2], b[0], b[1], b[2]] }).filter(|e| e[..3] != e[3..]).collect();
    ar.sort_unstable();
    ar.dedup();
    p.ar = ar;
    p
}
