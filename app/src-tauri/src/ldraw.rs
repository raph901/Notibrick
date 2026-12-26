//! Lit un modèle LDraw (.ldr, .mpd) ou Studio (.io) et en fait une notice 3D. Aucune IA : les positions sont dans le fichier.
use crate::pieces::*;
use base64::Engine;
use serde_json::{json, Map, Value};
use std::{collections::{HashMap, HashSet}, io::{Cursor, Read, Write}};

type Res<T> = Result<T, String>;
const MAX_TEXTE: u64 = 60 << 20;
const MAX_PIECES: u64 = 30_000;

pub struct Notice { pub json: Vec<u8>, pub etapes: usize, pub pieces: u64, pub auteur: String, pub avis: String }

#[derive(Clone, Default)]
struct Etape { refs: Vec<Ref>, vue: Option<[f64; 3]>, /// modèle couché sur la page : (côté, tour, hauteur)
    couche: Option<[f64; 3]> }
#[derive(Clone)]
struct Ref { couleur: String, t: V3, m: M3, nom: String }
#[derive(Default)]
struct Modele { etapes: Vec<Etape>, marquees: bool }

/// Texte du modèle et pièces jointes, quel que soit le format du fichier.
fn ouvrir(octets: &[u8]) -> Res<(String, Vec<(String, String)>)> {
    let txt = |b: &[u8]| String::from_utf8_lossy(b.strip_prefix(&[0xef, 0xbb, 0xbf]).unwrap_or(b)).into_owned();
    if !octets.starts_with(b"PK") {
        let t = txt(octets);
        if !t.lines().any(|l| ligne1(l.trim()).is_some()) { return Err("Ce fichier ne contient pas de modèle 3D lisible.".into()) }
        return Ok((t, vec![]))
    }
    let abime = "Ce fichier ne s'ouvre pas : il est abîmé.";
    let mut z = zip::ZipArchive::new(Cursor::new(octets)).map_err(|_| abime)?;
    if z.len() > 20_000 { return Err("Ce modèle est trop gros.".into()) }
    let (mut modele, mut jointes, mut total) = (None::<(u8, String)>, vec![], 0u64);
    for i in 0..z.len() {
        let nom = z.name_for_index(i).and_then(Result::ok).unwrap_or_default().to_lowercase().replace('\\', "/");
        let rang = match nom.as_str() { "model.ldr" => 1, "model2.ldr" => 2, _ => 0 };
        let piece = nom.contains("customparts/") && nom.ends_with(".dat");
        if rang == 0 && !piece { continue }
        let f = z.by_index(i).map_err(|e| if format!("{e:?}").to_lowercase().contains("password") { "Ce fichier Studio est protégé. Dans Studio, choisissez « Exporter au format LDraw », puis ouvrez ici le fichier obtenu." } else { abime })?;
        let mut b = vec![];
        f.take(MAX_TEXTE + 1).read_to_end(&mut b).map_err(|_| abime)?;
        total += b.len() as u64;
        if total > MAX_TEXTE { return Err("Ce modèle est trop gros.".into()) }
        if piece {
            let court = nom.split("customparts/").nth(1).unwrap_or("").trim_start_matches("parts/").trim_start_matches("p/").to_string();
            jointes.push((court, txt(&b)))
        } else if modele.as_ref().is_none_or(|m| m.0 > rang) { modele = Some((rang, txt(&b))) }
    }
    Ok((modele.ok_or("Cette archive ne contient ni notice 3D ni modèle Studio.")?.1, jointes))
}

fn lire_modele(lignes: &[&str]) -> Modele {
    let mut m = Modele::default();
    let (mut e, mut vue) = (Etape::default(), None);
    for l in lignes {
        if let Some(r) = ligne1(l) { e.refs.push(Ref { couleur: r.couleur, t: r.t, m: r.m, nom: r.nom }); continue }
        let p: Vec<&str> = l.split_whitespace().collect();
        if p.first() != Some(&"0") { continue }
        match p.get(1).copied() {
            Some("STEP") => {}
            Some("!VUE") => { let a: Vec<f64> = p[2..].iter().filter_map(|x| x.parse().ok()).collect(); if let [q, t, h] = a[..] { e.couche = Some([q, t, h]) } continue }
            Some("ROTSTEP") => {
                // la rotation vaut pour l'étape qu'elle termine et les suivantes
                if p.get(2) == Some(&"END") { vue = None } else if p.len() >= 5 {
                    let a: Vec<f64> = p[2..5].iter().filter_map(|x| x.parse().ok()).collect();
                    if let [x, y, z] = a[..] {
                        let b = match p.get(5).copied() { Some("ABS") => [0.; 3], Some("ADD") => vue.unwrap_or([30., 45., 0.]), _ => [30., 45., 0.] };
                        vue = Some([b[0] + x, b[1] + y, b[2] + z])
                    }
                }
            }
            _ => continue,
        }
        m.marquees = true;
        e.vue = vue;
        if !e.refs.is_empty() { m.etapes.push(std::mem::take(&mut e)) }
    }
    e.vue = vue;
    if !e.refs.is_empty() { m.etapes.push(e) }
    m
}

struct Usine<'a> {
    b: &'a mut Biblio, modeles: HashMap<String, Modele>, couleurs: HashMap<String, (String, String)>,
    scenes: HashMap<(String, String), usize>, fois: HashMap<usize, u64>, noms: HashMap<usize, String>,
    et: Vec<Value>, liste: Vec<(usize, Vec<(usize, u64)>)>, refs: Vec<String>, cle: HashMap<String, usize>, forme: Vec<String>, teinte: Vec<String>,
    rots: Vec<[f64; 9]>, irot: HashMap<[i64; 9], usize>, manque: HashSet<String>, colle: u64, auto: bool, total: u64, principal: String, jolis: HashMap<String, String>, boites: HashMap<String, (V3, V3)>,
}
const D: M3 = [[1., 0., 0.], [0., -1., 0.], [0., 0., -1.]];
const VIDE: &str = "?";

impl Usine<'_> {
    fn rot(&mut self, m: &M3) -> usize {
        let v: [f64; 9] = std::array::from_fn(|i| (m[i / 3][i % 3] * 1e5).round() / 1e5 + 0.);
        let n = self.rots.len();
        let k = v.map(|x| (x * 1e5).round() as i64);
        *self.irot.entry(k).or_insert_with(|| { self.rots.push(v); n })
    }
    fn piece(&mut self, r: &Ref) -> usize {
        let forme = self.b.trouver(&r.nom).unwrap_or_else(|| { self.manque.insert(r.nom.trim_end_matches(".dat").into()); VIDE.into() });
        // un motif imprimé reste une pièce à part dans la liste
        let k = format!("{}-{}", r.nom.trim_end_matches(".dat"), r.couleur);
        if let Some(&i) = self.cle.get(&k) { return i }
        let i = self.refs.len();
        self.cle.insert(k.clone(), i);
        self.refs.push(k);
        self.forme.push(forme);
        self.teinte.push(r.couleur.clone());
        i
    }
    /// Remet à plat les très petits sous-ensembles et ignore les autocollants.
    fn preparer(&mut self, nom: &str, couleur: &str, prof: u8) -> Vec<Etape> {
        let Some(m) = self.modeles.get(nom) else { return vec![] };
        let (etapes, marquees) = (m.etapes.clone(), m.marquees);
        let mut s: Vec<Etape> = etapes.into_iter().map(|e| Etape { vue: e.vue, couche: e.couche, refs: e.refs.into_iter().flat_map(|r| self.aplatir(r, couleur, prof)).collect() }).collect();
        s.retain(|e| !e.refs.is_empty());
        if !marquees && s.len() == 1 && s[0].refs.len() > 8 { if prof == 0 && self.principal == nom { self.auto = true } s = self.decouper(s.remove(0).refs) }
        s
    }
    fn aplatir(&mut self, mut r: Ref, couleur: &str, prof: u8) -> Vec<Ref> {
        if r.couleur == "16" || r.couleur == "24" { r.couleur = couleur.into() }
        if let Some(m) = self.modeles.get(&r.nom) {
            let dedans: Vec<Ref> = m.etapes.iter().flat_map(|e| e.refs.clone()).collect();
            if prof < 12 && dedans.len() <= 2 && !dedans.iter().any(|d| self.modeles.contains_key(&d.nom)) {
                return dedans.into_iter().flat_map(|d| { let q = Ref { t: add(app(&r.m, d.t), r.t), m: mul(&r.m, &d.m), couleur: d.couleur, nom: d.nom }; self.aplatir(q, &r.couleur, prof + 1) }).collect()
            }
            return vec![r]
        }
        if self.b.trouver(&r.nom).is_none() && (r.nom.contains("stick") || r.nom.starts_with("00")) { self.colle += 1; return vec![] }
        vec![r]
    }
    fn boite(&mut self, r: &Ref, prof: u8) -> (V3, V3) {
        let q = if let Some(q) = self.boites.get(&r.nom) { *q } else {
            let q = match self.modeles.get(&r.nom) {
                Some(mm) if prof < 12 => {
                    let l: Vec<Ref> = mm.etapes.iter().flat_map(|e| e.refs.clone()).collect();
                    l.iter().map(|d| self.boite(d, prof + 1)).reduce(|a, b| (std::array::from_fn(|i| a.0[i].min(b.0[i])), std::array::from_fn(|i| a.1[i].max(b.1[i])))).unwrap_or_default()
                }
                Some(_) => Default::default(),
                None => match self.b.trouver(&r.nom) { Some(f) => self.b.boite(&f), None => ([-0.5, -1.2, -0.5], [0.5, 0., 0.5]) },
            };
            self.boites.insert(r.nom.clone(), q);
            q
        };
        let (m, t) = (mul(&mul(&D, &r.m), &D), monde(r.t));
        let mut b = ([f64::MAX; 3], [f64::MIN; 3]);
        for k in 0..8 {
            let v = add(app(&m, std::array::from_fn(|i| if k >> i & 1 == 1 { q.1[i] } else { q.0[i] })), t);
            for i in 0..3 { b.0[i] = b.0[i].min(v[i]); b.1[i] = b.1[i].max(v[i]) }
        }
        b
    }
    /// Fichier sans étapes : on monte de bas en haut, par petits groupes voisins.
    fn decouper(&mut self, refs: Vec<Ref>) -> Vec<Etape> {
        let mut l: Vec<(i64, V3, Ref)> = refs.into_iter().map(|r| { let (a, b) = self.boite(&r, 0); (((a[1] + 0.05) / 0.4).floor() as i64, [(a[0] + b[0]) / 2., a[1], (a[2] + b[2]) / 2.], r) }).collect();
        l.sort_by_key(|x| x.0);
        let mut s = vec![];
        while !l.is_empty() {
            let bas = l[0].0;
            let n = l.iter().take_while(|x| x.0 == bas).count();
            let mut couche: Vec<_> = l.drain(..n).collect();
            while !couche.is_empty() {
                // depart : la piece la plus au fond a gauche, puis ses voisines
                let i = (0..couche.len()).min_by(|&a, &b| { let c = |i: usize| couche[i].1[0] + couche[i].1[2]; c(a).total_cmp(&c(b)) }).unwrap_or(0);
                let o = couche[i].1;
                couche.sort_by(|a, b| { let d = |v: V3| (v[0] - o[0]).powi(2) + (v[2] - o[2]).powi(2); d(a.1).total_cmp(&d(b.1)) });
                let k = if couche.len() <= 7 { couche.len() } else { 5 };
                s.push(Etape { refs: couche.drain(..k).map(|x| x.2).collect(), vue: None, couche: None })
            }
        }
        s
    }
    fn vue(&mut self, v: Option<[f64; 3]>, couche: Option<[f64; 3]>) -> (usize, f64, f64) {
        if let Some([q, t, h]) = couche { let m = crate::vision::Vue { tour: 0., haut: 0., pose: q as u8, ech: 1., x: 0., y: 0., noir: false }.tourne().map(|l| l.map(|x| x as f64)); return (self.rot(&m), t.rem_euclid(360.), h.clamp(-85., 85.)) }
        let Some([x, y, _]) = v else { return (self.rot(&ID), 35., 30.) };
        let x = (x + 180.).rem_euclid(360.) - 180.;
        let (q, l, a) = if x > 90. { (D, x - 180., -y) } else if x < -90. { (D, x + 180., -y) } else { (ID, x, y) };
        (self.rot(&q), (a.rem_euclid(360.) * 10.).round() / 10., l.clamp(-85., 85.))
    }
    fn scene(&mut self, nom: &str, couleur: &str, pile: &mut Vec<String>) -> Res<usize> {
        let k = (nom.to_string(), couleur.to_string());
        if let Some(&i) = self.scenes.get(&k) { return Ok(i) }
        if pile.iter().any(|p| p == nom) || pile.len() > 30 { return Err("Ce modèle se contient lui-même : le fichier est abîmé.".into()) }
        pile.push(nom.into());
        let etapes = self.preparer(nom, couleur, 0);
        let mut faites = vec![];
        // les sous-ensembles se construisent juste avant l'étape qui les utilise
        let id = self.scenes.len() + pile.len() * 100_000;
        for e in &etapes {
            let mut enfants: Vec<(usize, Vec<&Ref>)> = vec![];
            for r in e.refs.iter().filter(|r| self.modeles.contains_key(&r.nom)).collect::<Vec<_>>() {
                let c = self.scene(&r.nom, &r.couleur, pile)?;
                match enfants.iter_mut().find(|x| x.0 == c) { Some(x) => x.1.push(r), None => enfants.push((c, vec![r])) }
            }
            let (q, a, l) = self.vue(e.vue, e.couche);
            let (mut p, mut compte) = (vec![], Vec::<(usize, u64)>::new());
            for r in e.refs.iter().filter(|r| !self.modeles.contains_key(&r.nom)).collect::<Vec<_>>() {
                let i = self.piece(r);
                match compte.iter_mut().find(|x| x.0 == i) { Some(x) => x.1 += 1, None => compte.push((i, 1)) }
                p.push(self.pose(i, r));
            }
            if !p.is_empty() { faites.push(self.et.len()); self.et.push(json!({ "s": id, "q": q, "a": a, "l": l, "p": p })); self.liste.push((id, compte)) }
            for (c, rs) in enfants {
                let js: Vec<Value> = rs.into_iter().map(|r| { let mut v = self.pose(c, r); for (i, x) in [0., 1., 0.].iter().enumerate() { v[5 + i] = json!(x) } v }).collect();
                faites.push(self.et.len());
                self.et.push(json!({ "s": id, "q": q, "a": a, "l": l, "js": js }));
                self.liste.push((id, vec![]))
            }
            if self.et.len() > 4900 { return Err("Ce modèle a trop d'étapes.".into()) }
        }
        pile.pop();
        let n = self.scenes.len() + 1;
        for i in faites { self.et[i]["s"] = n.into(); self.liste[i].0 = n }
        self.scenes.insert(k, n);
        let joli = self.jolis.get(nom).map_or(nom, |s| s);
        let joli = joli.trim_end_matches(".ldr").trim_end_matches(".mpd").trim_end_matches(".dat").replace('_', " ");
        self.noms.insert(n, joli.chars().take(60).collect());
        Ok(n)
    }
    /// Ordre et direction de pose de chaque pièce, d'après le modèle déjà monté.
    fn sens(&mut self) {
        use crate::{moteur::R3, sens::*, vision::{faces, mm, mv, plus, Forme, Formes, Posee, F3}};
        use std::sync::Arc;
        let mut fo = Formes::new(std::mem::replace(self.b, Biblio::vide()));
        let formes: Vec<Option<Arc<Forme>>> = self.forme.iter().map(|f| fo.forme(f)).collect();
        *self.b = fo.b;
        let rots: Vec<R3> = self.rots.iter().map(|r| std::array::from_fn(|i| std::array::from_fn(|j| r[i * 3 + j] as f32))).collect();
        let nb = |v: &Value| v.as_f64().unwrap_or(0.) as f32;
        let fin = std::time::Instant::now() + std::time::Duration::from_secs(150);
        let mut faites: HashMap<usize, Vec<Posee>> = HashMap::new();
        let mut poids = 0usize;
        for e in &mut self.et {
            let s = e["s"].as_u64().unwrap_or(0) as usize;
            let base = faites.remove(&s).unwrap_or_default();
            let vue = rots.get(e["q"].as_u64().unwrap_or(0) as usize).copied().unwrap_or(crate::vision::I3);
            let mut objets = vec![];
            let mut places = vec![];
            // modèle énorme : on garde le sens par défaut plutôt que de remplir la mémoire
            poids += e["js"].as_array().into_iter().flatten().map(|v| faites.get(&(v[0].as_u64().unwrap_or(0) as usize)).map_or(0, |l| l.len())).sum::<usize>() + e["p"].as_array().map_or(0, |l| l.len());
            if poids > 40_000 { return }
            for (k, groupe) in [("p", false), ("js", true)] {
                for (i, v) in e[k].as_array().into_iter().flatten().enumerate() {
                    let (a, m) = (v[0].as_u64().unwrap_or(0) as usize, rots[v[1].as_u64().unwrap_or(0) as usize]);
                    let t: F3 = std::array::from_fn(|i| nb(&v[2 + i]));
                    let l: Vec<Posee> = if groupe { faites.get(&a).map(|l| l.iter().map(|p| Posee { f: p.f.clone(), m: mm(&m, &p.m), t: plus(mv(&m, p.t), t), c: p.c }).collect()).unwrap_or_default() } else { formes[a].iter().map(|f| Posee { f: f.clone(), m, t, c: faces([0.; 3]) }).collect() };
                    if l.is_empty() { continue }
                    objets.push(Objet { l, haut: std::array::from_fn(|i| nb(&v[5 + i])), groupe });
                    places.push((k, i));
                }
            }
            if objets.is_empty() { faites.insert(s, base); continue }
            let plan = planifier(&base, &objets, &vue, fin);
            let net = |d: F3| d.map(|x| json!(((x * 1000.).round() / 1000. + 0.) as f64));
            let mut ordre = vec![];
            for (i, d) in &plan {
                let (k, j) = places[*i];
                for (a, x) in net(*d).into_iter().enumerate() { e[k][j][5 + a] = x }
                if k == "p" { ordre.push(j) }
            }
            if let Some(l) = e["p"].as_array().filter(|l| l.len() == ordre.len()) { let l: Vec<Value> = ordre.iter().map(|j| l[*j].clone()).collect(); e["p"] = l.into() }
            let mut tout = base;
            tout.extend(objets.into_iter().flat_map(|o| o.l));
            faites.insert(s, tout);
        }
    }
    fn pose(&mut self, i: usize, r: &Ref) -> Value {
        let m = mul(&mul(&D, &r.m), &D);
        let t = monde(r.t).map(|x| (x * 1e4).round() / 1e4 + 0.);
        let l = (m[0][1].powi(2) + m[1][1].powi(2) + m[2][1].powi(2)).sqrt().max(1e-6);
        let d = [m[0][1], m[1][1], m[2][1]].map(|x| (x / l * 100.).round() / 100. + 0.);
        json!([i, self.rot(&m), t[0], t[1], t[2], d[0], d[1], d[2]])
    }
}

/// `couleurs` : contenu de couleurs.json ; `titre` : nom du fichier.
pub fn convertir(octets: &[u8], titre: &str, b: &mut Biblio, couleurs: &str) -> Res<Notice> {
    let (texte, jointes) = ouvrir(octets)?;
    b.perso.clear();
    let mut blocs: Vec<(String, Vec<&str>)> = vec![];
    let (mut dehors, mut jolis) = (false, HashMap::new());
    for l in texte.lines().map(str::trim) {
        if let Some(n) = l.strip_prefix("0 FILE ") { let k = n.trim().to_lowercase().replace('\\', "/"); jolis.insert(k.clone(), n.trim().to_string()); blocs.push((k, vec![])); dehors = false; continue }
        if l == "0 NOFILE" { dehors = true; continue }
        if dehors { continue }
        if blocs.is_empty() { if l.is_empty() { continue } blocs.push(("modèle".into(), vec![])) }
        if let Some(b) = blocs.last_mut() { b.1.push(l) }
    }
    let principal = blocs.first().ok_or("Ce fichier est vide.")?.0.clone();
    let auteur = blocs[0].1.iter().find_map(|l| l.strip_prefix("0 Author:")).map(|a| a.split('[').next().unwrap_or("").trim().chars().take(60).collect::<String>()).unwrap_or_default();
    let mut modeles = HashMap::new();
    for (n, t) in jointes { b.perso.insert(n, t); }
    for (i, (n, l)) in blocs.iter().enumerate() {
        let dessin = l.iter().any(|l| l.starts_with("3 ") || l.starts_with("4 "));
        if i > 0 && dessin { b.perso.insert(n.clone(), l.join("\n")); } else { modeles.entry(n.clone()).or_insert_with(|| lire_modele(l)); }
    }
    b.geo_vider();
    let couleurs = table(couleurs);
    let mut u = Usine { b, modeles, couleurs, scenes: HashMap::new(), fois: HashMap::new(), noms: HashMap::new(), et: vec![], liste: vec![], refs: vec![], cle: HashMap::new(), forme: vec![], teinte: vec![], rots: vec![], irot: HashMap::new(), manque: HashSet::new(), colle: 0, auto: false, total: 0, principal: principal.clone(), jolis, boites: HashMap::new() };
    let id = u.rot(&ID);
    let princ = u.scene(&principal, "71", &mut vec![])?;
    if u.et.is_empty() { return Err("Ce modèle ne contient aucune pièce.".into()) }
    u.sens();
    // combien de fois construire chaque sous-ensemble (les parents viennent après leurs enfants)
    u.fois.insert(princ, 1);
    for e in u.et.iter().rev() {
        let f = u.fois.get(&(e["s"].as_u64().unwrap_or(0) as usize)).copied().unwrap_or(0);
        for j in e["js"].as_array().into_iter().flatten() { let c = u.fois.entry(j[0].as_u64().unwrap_or(0) as usize).or_default(); *c = c.saturating_add(f) }
    }
    let mut q = vec![0u64; u.refs.len()];
    let mut etapes = vec![];
    for (n, (s, l)) in u.liste.iter().enumerate() {
        let f = u.fois.get(s).copied().unwrap_or(1).max(1);
        for (i, k) in l { q[*i] = q[*i].saturating_add(k.saturating_mul(f)) }
        etapes.push(json!([n + 1, n + 1, l.iter().map(|(i, k)| json!([u.refs[*i], k.saturating_mul(f)])).collect::<Vec<_>>()]));
    }
    u.total = q.iter().fold(0, |a, b| a.saturating_add(*b));
    if u.total > MAX_PIECES { return Err(format!("Ce modèle a trop de pièces ({}). La limite est de {MAX_PIECES}.", u.total)) }

    // géométrie
    let (mut geo, mut meta) = (vec![0u8; 0], Map::new());
    for f in u.forme.clone() {
        if meta.contains_key(&f) { continue }
        let p = if f == VIDE { cube() } else { u.b.pack(&f) };
        let grand = p.pos.len() > 65_535;
        let cale = |g: &mut Vec<u8>| while g.len() % 4 != 0 { g.push(0) };
        cale(&mut geo); let o = geo.len();
        p.pos.iter().flatten().for_each(|x| geo.extend((*x as i16).to_le_bytes()));
        cale(&mut geo); let on = geo.len();
        geo.extend(p.nor.iter().flatten().map(|x| *x as u8));
        cale(&mut geo); let oi = geo.len();
        p.idx.iter().flatten().for_each(|x| if grand { geo.extend(x.to_le_bytes()) } else { geo.extend((*x as u16).to_le_bytes()) });
        cale(&mut geo); let oe = geo.len();
        p.ar.iter().flatten().for_each(|x| geo.extend((*x as i16).to_le_bytes()));
        meta.insert(f, json!([o, p.pos.len(), on, oi, p.idx.len() * 3, oe, p.ar.len() * 2, grand as u8]));
        if geo.len() > 300 << 20 { return Err("Ce modèle est trop gros.".into()) }
    }
    cale4(&mut geo);
    let mut z = flate2::write::ZlibEncoder::new(vec![], flate2::Compression::new(6));
    let geo = z.write_all(&geo).and_then(|_| z.finish()).map_err(|e| e.to_string())?;

    let (mut pieces, mut hex) = (vec![], Map::new());
    for i in 0..u.refs.len() {
        let (cn, h) = u.couleurs.get(&u.teinte[i]).cloned().unwrap_or_else(|| directe(&u.teinte[i]));
        hex.insert(cn.clone(), h.into());
        let nom = u.refs[i].rsplit_once('-').map(|x| x.0).unwrap_or("");
        let (n, t) = if u.forme[i] == VIDE { ("Pièce non reconnue".into(), nom.to_string()) } else { crate::noms::nommer(&u.b.description(&u.forme[i]), nom) };
        pieces.push(json!([u.refs[i], n, t, cn, q[i]]));
    }
    let mut parties = vec![];
    let (mut avant, mut vus) = (0, HashSet::new());
    for (n, (s, _)) in u.liste.iter().enumerate() {
        if *s != avant { let suite = !vus.insert(*s); let nom = if *s == princ { "Modèle principal".to_string() } else { u.noms[s].clone() }; parties.push(json!([n + 1, if suite { format!("{nom} (suite)") } else { nom }])); avant = *s }
    }
    let sous: Map<String, Value> = u.noms.iter().filter(|(k, _)| **k != princ).map(|(k, v)| (k.to_string(), v.clone().into())).collect();
    let fois: Map<String, Value> = u.fois.iter().filter(|(_, v)| **v > 1).map(|(k, v)| (k.to_string(), (*v).into())).collect();
    let mut m: Vec<String> = u.manque.iter().cloned().collect();
    m.sort();
    let mut avis = vec![];
    if u.auto { avis.push("Le fichier n'a pas d'étapes : l'application les a créées, de bas en haut.".to_string()) }
    if !m.is_empty() { avis.push(format!("{} dans la bibliothèque, remplacée{} par un petit cube : {}{}.", if m.len() > 1 { format!("{} pièces absentes", m.len()) } else { "1 pièce absente".into() }, if m.len() > 1 { "s" } else { "" }, m.iter().take(6).cloned().collect::<Vec<_>>().join(", "), if m.len() > 6 { "…" } else { "" })) }
    if u.colle > 0 { avis.push("Les autocollants ne sont pas affichés.".into()) }
    let credit = format!("D'après le fichier « {titre} »{}.{} Formes des pièces : LDraw Parts Library, CC BY 2.0.", if auteur.is_empty() { String::new() } else { format!(" de {auteur}") }, if u.auto { " Étapes créées automatiquement." } else { "" });
    let j = json!({
        "D": { "pieces": pieces, "etapes": etapes }, "parties": parties, "sous": sous, "fois": fois, "appui": {}, "princ": princ, "credit": credit, "sans": true,
        "G3": { "meta": meta, "ref": u.refs.iter().cloned().zip(u.forme.iter().map(|f| Value::from(f.clone()))).collect::<Map<_, _>>(), "hex": hex, "tex": {}, "dec": {}, "rot": u.rots, "et": u.et, "refs": u.refs, "final": id, "faz": 35, "fel": 30 },
        "GEO": base64::engine::general_purpose::STANDARD.encode(geo)
    });
    Ok(Notice { json: serde_json::to_vec(&j).map_err(|e| e.to_string())?, etapes: u.et.len(), pieces: u.total, auteur, avis: avis.join(" ") })
}
fn cale4(g: &mut Vec<u8>) { while g.len() % 4 != 0 { g.push(0) } }
fn cube() -> Pack {
    let c: Vec<[i32; 3]> = (0..8).map(|k| [if k & 1 > 0 { 500 } else { -500 }, if k & 2 > 0 { 0 } else { -1200 }, if k & 4 > 0 { 500 } else { -500 }]).collect();
    let mut p = Pack { pos: vec![], nor: vec![], idx: vec![], ar: vec![] };
    for (f, n) in [([1, 3, 7, 5], [127, 0, 0]), ([0, 4, 6, 2], [-127, 0, 0]), ([2, 6, 7, 3], [0, 127, 0]), ([0, 1, 5, 4], [0, -127, 0]), ([4, 5, 7, 6], [0, 0, 127]), ([0, 2, 3, 1], [0, 0, -127])] {
        let o = p.pos.len() as u32;
        for (i, k) in f.iter().enumerate() { p.pos.push(c[*k]); p.nor.push(n.map(|x: i32| x as i8)); let (a, b) = (c[*k], c[f[(i + 1) % 4]]); if a < b { p.ar.push([a[0], a[1], a[2], b[0], b[1], b[2]]) } }
        p.idx.extend([[o, o + 1, o + 2], [o, o + 2, o + 3]]);
    }
    p
}
fn directe(c: &str) -> (String, String) {
    let h = c.to_lowercase().trim_start_matches("0x").trim_start_matches('#').to_string();
    if h.len() == 7 && h.bytes().all(|b| b.is_ascii_hexdigit()) { (format!("Couleur #{}", &h[1..]), h[1..].into()) } else { ("Gris clair".into(), "a0a5a9".into()) }
}
fn table(t: &str) -> HashMap<String, (String, String)> {
    serde_json::from_str::<Vec<(u32, String, String, u32)>>(t).unwrap_or_default().into_iter().map(|(k, n, h, _)| (k.to_string(), (crate::noms::couleur(&n), h))).collect()
}

#[cfg(test)]
mod essais {
    use super::*;
    const C: &str = include_str!("../donnees/couleurs.json");
    fn b() -> Biblio { Biblio::lire(std::fs::read(concat!(env!("CARGO_MANIFEST_DIR"), "/donnees/pieces.bin")).unwrap()).unwrap() }
    fn lire(t: &str) -> (Value, Notice) { let n = convertir(t.as_bytes(), "t", &mut b(), C).map_err(|e| panic!("{e}")).unwrap(); (serde_json::from_slice(&n.json).unwrap(), n) }
    #[test] fn sous_ensembles() {
        let (v, n) = lire("0 FILE a.ldr\n1 4 0 0 0 1 0 0 0 1 0 0 0 1 3001.dat\n0 STEP\n1 16 0 -24 0 1 0 0 0 1 0 0 0 1 roue.ldr\n1 16 80 -24 0 1 0 0 0 1 0 0 0 1 roue.ldr\n0 FILE roue.ldr\n1 16 0 0 0 1 0 0 0 1 0 0 0 1 3003.dat\n1 0 0 -8 0 1 0 0 0 1 0 0 0 1 3022.dat\n0 STEP\n1 0 0 -16 0 1 0 0 0 1 0 0 0 1 3022.dat\n");
        assert_eq!((n.etapes, n.pieces), (4, 7));
        let e = &v["G3"]["et"];
        assert_eq!(e[3]["js"].as_array().unwrap().len(), 2);
        assert_eq!(v["fois"][e[1]["s"].to_string()], 2);
        assert_eq!(v["D"]["pieces"][0][1], "Brique");
        assert_eq!(e[3]["js"][1][2], 4.0);
        assert_eq!(e[3]["js"][1][3], 1.2);
    }
    #[test] fn sans_etapes() {
        let t: String = (0..20).rev().map(|i| format!("1 4 0 {} 0 1 0 0 0 1 0 0 0 1 3001.dat\n", -24 * i)).collect();
        let (v, n) = lire(&t);
        assert!(n.etapes > 3 && n.avis.contains("bas en haut"));
        let h: Vec<f64> = v["G3"]["et"].as_array().unwrap().iter().flat_map(|e| e["p"].as_array().unwrap()).map(|p| p[3].as_f64().unwrap()).collect();
        assert!(h.windows(2).all(|w| w[0] <= w[1]));
    }
    #[test] fn abimes() {
        for t in ["", "bonjour", "1 4 0 0", "PK\u{3}\u{4}xx", "0 FILE a.ldr\n1 16 0 0 0 1 0 0 0 1 0 0 0 1 a.ldr"] { assert!(convertir(t.as_bytes(), "t", &mut b(), C).is_err(), "{t}") }
        let (_, n) = lire("1 4 0 0 0 1 0 0 0 1 0 0 0 1 zzz999.dat");
        assert!(n.avis.contains("zzz999"));
        assert!(lire("1 0x2ff8800 0 0 0 1 0 0 0 1 0 0 0 1 3001p01.dat").0["G3"]["hex"].to_string().contains("ff8800"));
    }
    #[test] fn boucle() {
        let a = "0 FILE a.ldr\n1 16 0 0 0 1 0 0 0 1 0 0 0 1 b.ldr\n1 4 0 0 0 1 0 0 0 1 0 0 0 1 3001.dat\n1 4 0 0 0 1 0 0 0 1 0 0 0 1 3001.dat\n1 4 0 0 0 1 0 0 0 1 0 0 0 1 3001.dat\n0 FILE b.ldr\n1 16 0 0 0 1 0 0 0 1 0 0 0 1 a.ldr\n";
        assert!(convertir(a.as_bytes(), "t", &mut b(), C).is_err());
    }
    #[test] fn bombe() {
        // chaque niveau contient 10 fois le suivant : 10^9 pièces
        let mut t = String::new();
        for i in 0..9 { t += &format!("0 FILE m{i}.ldr\n"); for _ in 0..10 { t += &format!("1 16 0 0 0 1 0 0 0 1 0 0 0 1 {}\n", if i == 8 { "3001.dat".into() } else { format!("m{}.ldr", i + 1) }) } if i % 2 == 0 { t += "0 STEP\n" } }
        assert!(convertir(t.as_bytes(), "t", &mut b(), C).is_err());
    }
}
